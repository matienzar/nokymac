use super::caps::NativeHandle;
use crate::runtime::vm::Value;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct QueuedItem {
    pub body: String,
    pub attempts: u32,
}

pub struct QueueState {
    pub ready: VecDeque<QueuedItem>,
    pub dlq: Vec<QueuedItem>,
    pub max_attempts: u32,
    pub acked: usize,
    pub requeued: usize,
}

#[derive(Clone)]
pub struct QueueCapHandle(pub Arc<Mutex<QueueState>>);

/// Mensaje arrendado linealmente (`unique QueueMsg`).
/// Si el agente consumidor sale sin ejecutar `queue_ack(msg)` ni `queue_nack(msg)`,
/// `Drop` reencola automáticamente el mensaje (o lo envía a Dead-Letter Queue tras `max_attempts`).
pub struct QueueMsgInner {
    pub queue: Arc<Mutex<QueueState>>,
    pub item: Option<QueuedItem>,
    pub settled: bool,
}

impl QueueMsgInner {
    fn reject_into_queue(&mut self) {
        if !self.settled {
            self.settled = true;
            if let Some(item) = self.item.take() {
                if let Ok(mut q) = self.queue.lock() {
                    if item.attempts >= q.max_attempts {
                        q.dlq.push(item);
                    } else {
                        q.requeued += 1;
                        q.ready.push_back(item);
                    }
                }
            }
        }
    }
}

impl Drop for QueueMsgInner {
    fn drop(&mut self) {
        self.reject_into_queue();
    }
}

#[derive(Clone)]
pub struct QueueMsgHandle(pub Arc<Mutex<QueueMsgInner>>);

fn borrow_queue<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a QueueCapHandle, String> {
    match val {
        Some(Value::Handle(NativeHandle::QueueCap(q))) => Ok(q),
        _ => Err(format!("{}: se esperaba QueueCap", fn_name)),
    }
}

fn borrow_msg<'a>(val: Option<&'a Value>, fn_name: &str) -> Result<&'a QueueMsgHandle, String> {
    match val {
        Some(Value::Handle(NativeHandle::QueueMsg(m))) => Ok(m),
        _ => Err(format!("{}: se esperaba QueueMsg", fn_name)),
    }
}

fn take_msg(val: Value, fn_name: &str) -> Result<QueueMsgHandle, String> {
    match val {
        Value::Handle(NativeHandle::QueueMsg(m)) => Ok(m),
        _ => Err(format!("{}: se esperaba unique QueueMsg", fn_name)),
    }
}

pub fn try_call_queue(func_name: &str, mut args: Vec<Value>) -> Option<Result<Value, String>> {
    match func_name {
        "queue_open" => Some(match args.first() {
            Some(Value::Int(max_att)) if *max_att > 0 => {
                Ok(Value::Handle(NativeHandle::QueueCap(QueueCapHandle(
                    Arc::new(Mutex::new(QueueState {
                        ready: VecDeque::new(),
                        dlq: Vec::new(),
                        max_attempts: *max_att as u32,
                        acked: 0,
                        requeued: 0,
                    })),
                ))))
            }
            _ => Err("queue_open espera (Int > 0) como max_attempts".into()),
        }),
        "queue_push" => Some(match (borrow_queue(args.first(), "queue_push"), args.get(1)) {
            (Ok(q), Some(Value::String(payload))) => {
                let mut guard = q.0.lock().unwrap();
                guard.ready.push_back(QueuedItem {
                    body: payload.clone(),
                    attempts: 0,
                });
                Ok(Value::Bool(true))
            }
            (Err(e), _) => Err(e),
            _ => Err("queue_push espera (QueueCap, String)".into()),
        }),
        "queue_lease" => Some(match borrow_queue(args.first(), "queue_lease") {
            Ok(q) => {
                let mut guard = q.0.lock().unwrap();
                match guard.ready.pop_front() {
                    Some(mut item) => {
                        item.attempts += 1;
                        let q_arc = Arc::clone(&q.0);
                        drop(guard);
                        let msg_handle = Value::Handle(NativeHandle::QueueMsg(QueueMsgHandle(
                            Arc::new(Mutex::new(QueueMsgInner {
                                queue: q_arc,
                                item: Some(item),
                                settled: false,
                            })),
                        )));
                        Ok(Value::Enum {
                            enum_name: "QueueLease".into(),
                            variant: "QueueItem".into(),
                            args: vec![msg_handle],
                        })
                    }
                    None => Ok(Value::Enum {
                        enum_name: "QueueLease".into(),
                        variant: "QueueEmpty".into(),
                        args: vec![],
                    }),
                }
            }
            Err(e) => Err(e),
        }),
        "queue_msg_body" => Some(borrow_msg(args.first(), "queue_msg_body").and_then(|m| {
            let guard = m.0.lock().unwrap();
            guard
                .item
                .as_ref()
                .map(|it| Value::String(it.body.clone()))
                .ok_or_else(|| "QueueMsg ya consumido".into())
        })),
        "queue_msg_attempts" => Some(
            borrow_msg(args.first(), "queue_msg_attempts").and_then(|m| {
                let guard = m.0.lock().unwrap();
                guard
                    .item
                    .as_ref()
                    .map(|it| Value::Int(it.attempts as i64))
                    .ok_or_else(|| "QueueMsg ya consumido".into())
            }),
        ),
        "queue_ack" => Some({
            if args.len() != 1 {
                return Some(Err("queue_ack espera (unique QueueMsg)".into()));
            }
            let msg = match take_msg(args.pop().unwrap(), "queue_ack") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            let mut inner = msg.0.lock().unwrap();
            if inner.settled {
                return Some(Err("queue_ack: el mensaje ya fue confirmado".into()));
            }
            inner.settled = true;
            inner.item = None;
            let mut q = inner.queue.lock().unwrap();
            q.acked += 1;
            Ok(Value::Bool(true))
        }),
        "queue_nack" => Some({
            if args.len() != 1 {
                return Some(Err("queue_nack espera (unique QueueMsg)".into()));
            }
            let msg = match take_msg(args.pop().unwrap(), "queue_nack") {
                Ok(m) => m,
                Err(e) => return Some(Err(e)),
            };
            let mut inner = msg.0.lock().unwrap();
            inner.reject_into_queue();
            Ok(Value::Bool(true))
        }),
        "queue_len" => Some(borrow_queue(args.first(), "queue_len").map(|q| {
            let guard = q.0.lock().unwrap();
            Value::Int(guard.ready.len() as i64)
        })),
        "queue_dlq_len" => Some(borrow_queue(args.first(), "queue_dlq_len").map(|q| {
            let guard = q.0.lock().unwrap();
            Value::Int(guard.dlq.len() as i64)
        })),
        "queue_acked_count" => Some(borrow_queue(args.first(), "queue_acked_count").map(|q| {
            let guard = q.0.lock().unwrap();
            Value::Int(guard.acked as i64)
        })),
        "queue_requeued_count" => Some(borrow_queue(args.first(), "queue_requeued_count").map(|q| {
            let guard = q.0.lock().unwrap();
            Value::Int(guard.requeued as i64)
        })),
        _ => None,
    }
}
