#[cfg(target_os = "macos")]
use std::cell::RefCell;
#[cfg(target_os = "macos")]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_os = "macos")]
use objc2::AnyThread;
#[cfg(target_os = "macos")]
use objc2::rc::Retained;
#[cfg(target_os = "macos")]
use objc2_core_haptics::{
    CHHapticDynamicParameter, CHHapticEngine, CHHapticEvent, CHHapticEventParameter,
    CHHapticEventParameterIDHapticIntensity, CHHapticEventParameterIDHapticSharpness,
    CHHapticEventTypeHapticTransient, CHHapticPattern, CHHapticPatternPlayer,
    CHHapticTimeImmediate,
};
#[cfg(target_os = "macos")]
use objc2_foundation::NSArray;
#[cfg(target_os = "macos")]
use objc2_game_controller::{GCController, GCDeviceHaptics, GCHapticsLocalityDefault};

#[cfg(target_os = "macos")]
static HAPTIC_ERROR_REPORTED: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "macos")]
static HAPTIC_READY_REPORTED: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "macos")]
struct HapticsSession {
    controller: usize,
    engine: Retained<CHHapticEngine>,
    pattern: Retained<CHHapticPattern>,
}

#[cfg(target_os = "macos")]
thread_local! {
    static HAPTICS_SESSION: RefCell<Option<HapticsSession>> = const { RefCell::new(None) };
}

#[cfg(target_os = "macos")]
pub fn pulse() -> bool {
    // SAFETY: `controllers()` 返回框架持有的 `Retained<NSArray<GCController>>`，
    // ARC 保证数组与其中的控制器在本次循环内始终存活；这里只做只读访问。
    let controllers = unsafe { GCController::controllers() };
    for controller in controllers.iter() {
        // SAFETY: `controller` 来自上面的框架数组，存活期覆盖本次迭代；
        // `haptics()` 只做只读查询，返回的 `GCDeviceHaptics` 由框架持有。
        let Some(haptics) = (unsafe { controller.haptics() }) else {
            continue;
        };
        let key = Retained::as_ptr(&controller) as usize;
        let played = HAPTICS_SESSION.with(|slot| {
            let mut slot = slot.borrow_mut();
            if slot
                .as_ref()
                .is_none_or(|session| session.controller != key)
            {
                *slot = HapticsSession::new(key, &haptics);
            }
            let played = slot.as_ref().is_some_and(|session| session.play());
            if !played {
                *slot = None;
            }
            played
        });
        if played {
            return true;
        }
    }
    false
}

#[cfg(not(target_os = "macos"))]
pub fn pulse() -> bool {
    false
}

#[cfg(target_os = "macos")]
impl HapticsSession {
    fn new(controller: usize, haptics: &GCDeviceHaptics) -> Option<Self> {
        // SAFETY: `haptics` 是调用方从 `GCController::haptics()` 取得的存活对象；
        // 先用 `respondsToSelector:` 确认对方实现了 `createEngineWithLocality:` 再发送，
        // 参数是框架导出的 `GCHapticsLocalityDefault` 常量，返回类型声明为
        // `Option<Retained<CHHapticEngine>>`，与该方法“返回 +1 对象或 nil”的所有权约定一致。
        unsafe {
            let responds: bool = objc2::msg_send![
                haptics,
                respondsToSelector: objc2::sel!(createEngineWithLocality:)
            ];
            if !responds {
                return None;
            }
            let engine: Option<Retained<CHHapticEngine>> = objc2::msg_send![
                haptics,
                createEngineWithLocality: GCHapticsLocalityDefault
            ];
            let engine = engine?;
            engine.setPlaysHapticsOnly(true);
            if engine.startAndReturnError().is_err() {
                report_failure("启动 CoreHaptics 引擎失败");
                return None;
            }
            let pattern = build_pattern()?;
            if !HAPTIC_READY_REPORTED.swap(true, Ordering::Relaxed) {
                eprintln!("MOX HMI Studio: DualSense CoreHaptics 震动已就绪");
            }
            Some(Self {
                controller,
                engine,
                pattern,
            })
        }
    }

    fn play(&self) -> bool {
        // SAFETY: `self.engine` 与 `self.pattern` 都由本会话持有且仍然存活，pattern 是
        // 为该引擎创建的；两个调用都是 CoreHaptics 的绑定方法，错误通过返回值传出。
        unsafe {
            let Ok(player) = self.engine.createPlayerWithPattern_error(&self.pattern) else {
                report_failure("创建震动 Pattern Player 失败");
                return false;
            };
            if player.startAtTime_error(CHHapticTimeImmediate).is_err() {
                report_failure("播放震动 Pattern 失败");
                return false;
            }
        }
        true
    }
}

/// 构造一次短促的 DualSense 震动 pattern。
///
/// # Safety
///
/// 只能在 CoreHaptics 可用的线程上调用（当前只由 `HapticsSession::new` 调用）。
/// 内部的 `alloc`/`init…` 遵循 CoreHaptics 的初始化约定，参数数组由 `Retained`
/// 对象构成，因此在调用期间保持存活。
#[cfg(target_os = "macos")]
unsafe fn build_pattern() -> Option<Retained<CHHapticPattern>> {
    unsafe {
        let intensity = CHHapticEventParameter::initWithParameterID_value(
            CHHapticEventParameter::alloc(),
            CHHapticEventParameterIDHapticIntensity,
            0.72,
        );
        let sharpness = CHHapticEventParameter::initWithParameterID_value(
            CHHapticEventParameter::alloc(),
            CHHapticEventParameterIDHapticSharpness,
            0.64,
        );
        let parameters = NSArray::from_retained_slice(&[intensity, sharpness]);
        let event = CHHapticEvent::initWithEventType_parameters_relativeTime(
            CHHapticEvent::alloc(),
            CHHapticEventTypeHapticTransient,
            &parameters,
            0.0,
        );
        let events = NSArray::from_retained_slice(&[event]);
        let dynamic_parameters = NSArray::<CHHapticDynamicParameter>::from_slice(&[]);
        match CHHapticPattern::initWithEvents_parameters_error(
            CHHapticPattern::alloc(),
            &events,
            &dynamic_parameters,
        ) {
            Ok(pattern) => Some(pattern),
            Err(_) => {
                report_failure("创建震动 Pattern 失败");
                None
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn report_failure(message: &str) {
    if !HAPTIC_ERROR_REPORTED.swap(true, Ordering::Relaxed) {
        eprintln!("MOX HMI Studio: {message}，将回退到手柄 rumble");
    }
}
