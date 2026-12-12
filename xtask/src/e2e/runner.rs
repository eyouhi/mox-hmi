use super::*;

impl Harness {
    pub fn run_flows(&mut self, url: &str) -> Result<(), String> {
        self.navigate(url)?;
        if self.only_flow.is_some() {
            self.eval("localStorage.clear()")?;
            self.reload()?;
            self.wait_ready()?;
        }
        let result = (|| {
            self.flow(1, "WebGPU and startup", Self::flow_startup)?;
            self.flow(2, "Default project and screens", Self::flow_default_project)?;
            self.flow(3, "Add, autosave, reload", Self::flow_add_and_reload)?;
            self.flow(4, "Create a 3D screen", Self::flow_create_3d_screen)?;
            self.flow(5, "Operation guide and F1", Self::flow_operation_guide)?;
            self.flow(6, "2D selection and center snap", Self::flow_select_2d)?;
            self.flow(7, "2D keyboard nudge", Self::flow_keyboard_nudge_2d)?;
            self.flow(
                8,
                "2D DualSense move and haptic path",
                Self::flow_gamepad_2d,
            )?;
            self.flow(9, "Edit and undo", Self::flow_edit_and_undo)?;
            self.flow(10, "3D picking", Self::flow_select_3d)?;
            self.flow(11, "3D keyboard move", Self::flow_keyboard_move_3d)?;
            self.flow(12, "3D DualSense move", Self::flow_gamepad_3d)?;
            self.flow(13, "3D trackpad device move", Self::flow_trackpad_move_3d)?;
            self.flow(14, "Tag simulation", Self::flow_tag_simulation)?;
            self.flow(
                15,
                "Runtime and button write",
                Self::flow_runtime_write_isolation,
            )?;
            self.flow(16, "Invalid import", Self::flow_invalid_import)?;
            self.flow(
                17,
                "Accessibility and reflow",
                Self::flow_accessibility_and_reflow,
            )?;
            self.flow(
                18,
                "2D marquee, clipboard and group undo",
                Self::flow_selection_and_clipboard_2d,
            )?;
            self.flow(
                19,
                "3D marquee and group drag",
                Self::flow_selection_and_group_drag_3d,
            )?;
            self.flow(
                20,
                "Text field shortcut isolation",
                Self::flow_shortcut_isolation_in_text_fields,
            )?;
            self.flow(
                21,
                "Mouse, touchpad, keyboard and DualSense parity",
                Self::flow_input_capability_audit,
            )?;
            self.flow(
                22,
                "Left tree follows selection",
                Self::flow_tree_follows_selection,
            )?;
            self.flow(
                23,
                "Panel layout and canvas overlays",
                Self::flow_panel_layout_and_overlays,
            )
        })();
        match result {
            Ok(()) => {
                ensure!(self.no_overflow()?, "页面出现横向溢出");
                let errors = self.console_errors()?;
                ensure!(
                    errors.is_empty(),
                    "浏览器控制台错误:\n{}",
                    errors.join("\n")
                );
                if let Some(flow) = self.only_flow {
                    println!("PASS: flow {flow}/{TOTAL_FLOWS}");
                } else {
                    println!("PASS: {TOTAL_FLOWS}/{TOTAL_FLOWS} browser flows");
                }
                Ok(())
            }
            Err(error) => {
                if let Ok(text) = self.text("selection-id") {
                    eprintln!("selection before screenshot: {text:?}");
                }
                let _ = self.screenshot("/tmp/mox-hmi-failure.png");
                if let Ok(text) = self.text("selection-id") {
                    eprintln!("selection after screenshot: {text:?}");
                }
                eprintln!("FAIL: flow {}: {error}", self.current_flow);
                if let Ok(logs) = self.logs() {
                    eprintln!("Last 100 browser lines:");
                    for line in logs.iter().rev().take(100).rev() {
                        eprintln!("{line}");
                    }
                }
                Err(error)
            }
        }
    }
}
