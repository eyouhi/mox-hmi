use hmi_control_protocol::{BrowserMessage, ControlState, ServerMessage};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::{Mutex, mpsc, oneshot};
use tokio::time::{Duration, timeout};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
/// 审计日志里单条参数的最大字节数，超出只记录长度，避免 `import_project` 之类
/// 的大载荷把日志撑爆。
const AUDIT_PARAM_LIMIT: usize = 4_096;

/// AI 控制请求的 JSONL 审计日志。
///
/// 每条请求追加一行：时间戳、会话、动作、参数（超长截断）、结果与耗时。
/// 写盘失败不会影响请求本身。
#[derive(Debug)]
pub struct AuditLog {
    path: PathBuf,
}

impl AuditLog {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn append(&self, entry: &Value) {
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        else {
            return;
        };
        let _ = writeln!(file, "{entry}");
    }
}

fn audit_entry(
    session_id: u64,
    action: &str,
    label: &str,
    params: Value,
    result: &Result<BrowserReply, String>,
    elapsed: Duration,
) -> Value {
    let params = match serde_json::to_string(&params) {
        Ok(raw) if raw.len() <= AUDIT_PARAM_LIMIT => params,
        Ok(raw) => json!({ "_truncated": true, "bytes": raw.len() }),
        Err(_) => json!({ "_unserializable": true }),
    };
    let ts_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default();
    json!({
        "ts_ms": ts_ms,
        "session_id": session_id,
        "action": action,
        "label": label,
        "params": params,
        "ok": result.as_ref().ok().map(|reply| reply.ok),
        "error": match result {
            Ok(reply) => reply.error.clone(),
            Err(error) => Some(error.clone()),
        },
        "duration_ms": elapsed.as_millis() as u64,
        "document_revision": result
            .as_ref()
            .ok()
            .map(|reply| reply.state.document_revision),
    })
}

#[derive(Clone)]
pub struct ControlHub {
    inner: Arc<HubInner>,
    token: Option<String>,
    next_session_id: Arc<AtomicU64>,
    audit: Option<Arc<AuditLog>>,
}

struct HubInner {
    browser: Mutex<Option<BrowserHandle>>,
    last_state: Mutex<ControlState>,
    ai_connected: AtomicBool,
}

#[derive(Clone)]
pub struct BrowserHandle {
    pub session_id: u64,
    tx: mpsc::UnboundedSender<ServerMessage>,
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<BrowserReply>>>>,
    next_request_id: Arc<AtomicU64>,
    state: Arc<Mutex<ControlState>>,
}

#[derive(Debug, Clone)]
pub struct BrowserReply {
    pub ok: bool,
    pub result: Value,
    pub error: Option<String>,
    pub state: ControlState,
    pub duration_ms: u64,
}

impl ControlHub {
    pub fn new(token: Option<String>) -> Self {
        Self {
            inner: Arc::new(HubInner {
                browser: Mutex::new(None),
                last_state: Mutex::new(ControlState::default()),
                ai_connected: AtomicBool::new(false),
            }),
            token,
            next_session_id: Arc::new(AtomicU64::new(1)),
            audit: None,
        }
    }

    /// 与 [`ControlHub::new`] 相同，但把每一条到达浏览器的 AI 请求写入 JSONL 审计日志。
    pub fn with_audit_log(token: Option<String>, path: impl Into<PathBuf>) -> Self {
        let mut hub = Self::new(token);
        hub.audit = Some(Arc::new(AuditLog::new(path)));
        hub
    }

    pub fn token_matches(&self, candidate: Option<&str>) -> bool {
        match &self.token {
            Some(expected) => candidate == Some(expected.as_str()),
            None => true,
        }
    }

    pub fn mark_ai_connected(&self) {
        self.inner.ai_connected.store(true, Ordering::Relaxed);
    }

    pub fn mark_ai_disconnected(&self) {
        self.inner.ai_connected.store(false, Ordering::Relaxed);
    }

    pub fn ai_connected(&self) -> bool {
        self.inner.ai_connected.load(Ordering::Relaxed)
    }

    pub async fn register(
        &self,
        state: ControlState,
        tx: mpsc::UnboundedSender<ServerMessage>,
    ) -> BrowserHandle {
        let state = Arc::new(Mutex::new(state));
        let handle = BrowserHandle {
            session_id: self.next_session_id.fetch_add(1, Ordering::Relaxed),
            tx,
            pending: Arc::new(Mutex::new(HashMap::new())),
            next_request_id: Arc::new(AtomicU64::new(1)),
            state: state.clone(),
        };
        *self.inner.browser.lock().await = Some(handle.clone());
        *self.inner.last_state.lock().await = state.lock().await.clone();
        handle
    }

    pub async fn unregister(&self, session_id: u64) {
        let mut browser = self.inner.browser.lock().await;
        if browser
            .as_ref()
            .is_some_and(|handle| handle.session_id == session_id)
        {
            *browser = None;
        }
    }

    pub async fn request(
        &self,
        action: &str,
        label: &str,
        params: Value,
    ) -> Result<BrowserReply, String> {
        let handle = self
            .inner
            .browser
            .lock()
            .await
            .clone()
            .ok_or_else(|| "MOX HMI 浏览器尚未连接控制隧道，请先打开 HMI 页面".to_string())?;
        let audit_params = self.audit.as_ref().map(|_| params.clone());
        let started = Instant::now();
        let result = handle.request(action, label, params).await;
        if let (Some(audit), Some(params)) = (self.audit.as_ref(), audit_params) {
            audit.append(&audit_entry(
                handle.session_id,
                action,
                label,
                params,
                &result,
                started.elapsed(),
            ));
        }
        let reply = result?;
        *self.inner.last_state.lock().await = reply.state.clone();
        Ok(reply)
    }

    pub async fn status(&self) -> Value {
        let browser = self.inner.browser.lock().await.clone();
        let (connected, session_id, state) = match browser {
            Some(handle) => (
                true,
                Some(handle.session_id),
                handle.state.lock().await.clone(),
            ),
            None => (false, None, self.inner.last_state.lock().await.clone()),
        };
        json!({
            "connected": connected,
            "session_id": session_id,
            "token_required": self.token.is_some(),
            "state": state,
        })
    }
}

impl BrowserHandle {
    pub async fn update_state(&self, state: ControlState) {
        *self.state.lock().await = state;
    }

    async fn request(
        &self,
        action: &str,
        label: &str,
        params: Value,
    ) -> Result<BrowserReply, String> {
        let id = self.next_request_id.fetch_add(1, Ordering::Relaxed);
        let (response_tx, response_rx) = oneshot::channel();
        self.pending.lock().await.insert(id, response_tx);

        let message = ServerMessage::Request {
            id,
            action: action.to_string(),
            label: label.to_string(),
            params,
        };
        if self.tx.send(message).is_err() {
            self.pending.lock().await.remove(&id);
            return Err("控制隧道已断开".to_string());
        }

        match timeout(REQUEST_TIMEOUT, response_rx).await {
            Ok(Ok(reply)) => {
                *self.state.lock().await = reply.state.clone();
                Ok(reply)
            }
            Ok(Err(_)) => {
                self.pending.lock().await.remove(&id);
                Err("浏览器在返回结果前断开".to_string())
            }
            Err(_) => {
                self.pending.lock().await.remove(&id);
                Err("等待浏览器执行超时（20 秒）".to_string())
            }
        }
    }

    pub async fn complete(&self, message: BrowserMessage) {
        let BrowserMessage::Response {
            id,
            ok,
            result,
            error,
            state,
            duration_ms,
        } = message
        else {
            return;
        };
        *self.state.lock().await = state.clone();
        if let Some(sender) = self.pending.lock().await.remove(&id) {
            let _ = sender.send(BrowserReply {
                ok,
                result,
                error,
                state,
                duration_ms,
            });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use hmi_control_protocol::BrowserMessage;
    use serde_json::json;
    use tokio::sync::mpsc;

    fn state(revision: u64) -> ControlState {
        ControlState {
            project_name: "测试工程".to_string(),
            document_revision: revision,
            ..ControlState::default()
        }
    }

    #[test]
    fn token_matches_is_open_without_configured_token() {
        let hub = ControlHub::new(None);
        assert!(hub.token_matches(None));
        assert!(hub.token_matches(Some("anything")));
    }

    #[test]
    fn token_matches_requires_the_exact_token() {
        let hub = ControlHub::new(Some("secret".to_string()));
        assert!(hub.token_matches(Some("secret")));
        assert!(!hub.token_matches(Some("Secret")));
        assert!(!hub.token_matches(Some("")));
        assert!(!hub.token_matches(None));
    }

    #[tokio::test]
    async fn request_without_browser_fails_fast() {
        let hub = ControlHub::new(None);
        let error = hub
            .request("status", "查看状态", json!({}))
            .await
            .expect_err("没有浏览器连接时必须报错");
        assert!(error.contains("尚未连接"), "{error}");
    }

    #[tokio::test]
    async fn register_replaces_the_previous_session() {
        let hub = ControlHub::new(None);
        let (first_tx, _first_rx) = mpsc::unbounded_channel();
        let first = hub.register(state(1), first_tx).await;
        let status = hub.status().await;
        assert_eq!(status["connected"], json!(true));
        assert_eq!(status["session_id"], json!(first.session_id));
        assert_eq!(status["token_required"], json!(false));

        let (second_tx, _second_rx) = mpsc::unbounded_channel();
        let second = hub.register(state(2), second_tx).await;
        assert_ne!(first.session_id, second.session_id);
        assert_eq!(hub.status().await["session_id"], json!(second.session_id));

        // 旧会话注销不应影响当前会话
        hub.unregister(first.session_id).await;
        assert_eq!(hub.status().await["connected"], json!(true));

        hub.unregister(second.session_id).await;
        let status = hub.status().await;
        assert_eq!(status["connected"], json!(false));
        assert_eq!(status["session_id"], json!(null));
        // 断开后仍保留最后一次已知状态
        assert_eq!(status["state"]["document_revision"], json!(2));
    }

    #[tokio::test]
    async fn request_round_trip_returns_browser_reply_and_updates_state() {
        let hub = ControlHub::new(None);
        let (tx, mut rx) = mpsc::unbounded_channel();
        let browser = hub.register(state(1), tx).await;

        let responder = tokio::spawn({
            let browser = browser.clone();
            async move {
                let Some(ServerMessage::Request {
                    id,
                    action,
                    label,
                    params,
                }) = rx.recv().await
                else {
                    panic!("浏览器应收到控制请求");
                };
                assert_eq!(action, "select_node");
                assert_eq!(label, "选中节点");
                assert_eq!(params, json!({ "node_id": "node.ahu" }));
                browser
                    .complete(BrowserMessage::Response {
                        id,
                        ok: true,
                        result: json!({ "summary": "ok" }),
                        error: None,
                        state: state(7),
                        duration_ms: 12,
                    })
                    .await;
            }
        });

        let reply = hub
            .request("select_node", "选中节点", json!({ "node_id": "node.ahu" }))
            .await
            .expect("请求应成功");
        responder.await.expect("responder 任务");

        assert!(reply.ok);
        assert_eq!(reply.result, json!({ "summary": "ok" }));
        assert_eq!(reply.duration_ms, 12);
        assert_eq!(reply.state.document_revision, 7);
        assert_eq!(hub.status().await["state"]["document_revision"], json!(7));
    }

    #[tokio::test]
    async fn request_fails_when_the_tunnel_is_closed() {
        let hub = ControlHub::new(None);
        let (tx, rx) = mpsc::unbounded_channel();
        let _browser = hub.register(state(1), tx).await;
        drop(rx);

        let error = hub
            .request("status", "查看状态", json!({}))
            .await
            .expect_err("隧道关闭时必须报错");
        assert!(error.contains("已断开"), "{error}");
    }

    #[tokio::test]
    async fn complete_ignores_unknown_ids_and_non_response_messages() {
        let hub = ControlHub::new(None);
        let (tx, _rx) = mpsc::unbounded_channel();
        let browser = hub.register(state(1), tx).await;

        browser
            .complete(BrowserMessage::Hello {
                protocol: hmi_control_protocol::PROTOCOL_VERSION,
                token: None,
                app: "测试".to_string(),
                state: state(9),
            })
            .await;
        assert_eq!(hub.status().await["state"]["document_revision"], json!(1));

        // 未知 id 不会 panic，状态仍然按浏览器上报更新
        browser
            .complete(BrowserMessage::Response {
                id: 999,
                ok: true,
                result: json!(null),
                error: None,
                state: state(3),
                duration_ms: 0,
            })
            .await;
        assert_eq!(hub.status().await["state"]["document_revision"], json!(3));
    }

    #[tokio::test]
    async fn audit_log_records_every_request_and_truncates_large_params() {
        let path = std::env::temp_dir().join(format!("mox-hmi-audit-{}.log", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let hub = ControlHub::with_audit_log(None, path.clone());
        let (tx, mut rx) = mpsc::unbounded_channel();
        let browser = hub.register(state(1), tx).await;

        let responder = tokio::spawn({
            let browser = browser.clone();
            async move {
                for revision in [5_u64, 6] {
                    let Some(ServerMessage::Request { id, .. }) = rx.recv().await else {
                        panic!("浏览器应收到控制请求");
                    };
                    browser
                        .complete(BrowserMessage::Response {
                            id,
                            ok: true,
                            result: json!({}),
                            error: None,
                            state: state(revision),
                            duration_ms: 3,
                        })
                        .await;
                }
            }
        });

        hub.request("write_tag", "写入 Tag", json!({ "tag_id": "bas.x" }))
            .await
            .expect("请求应成功");
        hub.request(
            "import_project",
            "导入工程",
            json!({ "raw": "x".repeat(8_192) }),
        )
        .await
        .expect("请求应成功");
        responder.await.expect("responder 任务");

        let raw = std::fs::read_to_string(&path).expect("审计日志应已写入");
        let entries = raw
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).expect("每行应为 JSON"))
            .collect::<Vec<_>>();
        assert_eq!(entries.len(), 2);

        assert_eq!(entries[0]["action"], json!("write_tag"));
        assert_eq!(entries[0]["label"], json!("写入 Tag"));
        assert_eq!(entries[0]["params"]["tag_id"], json!("bas.x"));
        assert_eq!(entries[0]["ok"], json!(true));
        assert_eq!(entries[0]["document_revision"], json!(5));
        assert_eq!(entries[0]["session_id"], json!(browser.session_id));

        assert_eq!(entries[1]["action"], json!("import_project"));
        assert_eq!(entries[1]["params"]["_truncated"], json!(true));
        assert!(entries[1]["params"]["bytes"].as_u64().unwrap_or(0) > AUDIT_PARAM_LIMIT as u64);

        let _ = std::fs::remove_file(&path);
    }
}
