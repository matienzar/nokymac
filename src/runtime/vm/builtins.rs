use super::concurrency::ChannelHandle;
use super::Value;

pub(super) fn call_builtin(func_name: &str, eval_args: &[Value]) -> Result<Value, String> {
    match func_name {
        "channel" => Ok(Value::Channel(ChannelHandle::new())),
        "send" => {
            if let (Some(Value::Channel(ch)), Some(val)) = (eval_args.first(), eval_args.get(1)) {
                ch.send(val.clone())?;
                Ok(Value::Unit)
            } else {
                Err("send espera (Channel[T], T)".into())
            }
        }
        "recv" => {
            if let Some(Value::Channel(ch)) = eval_args.first() {
                ch.recv()
            } else {
                Err("recv espera un Channel[T]".into())
            }
        }
        "calculate_metrics" => {
            println!("  [VM-NATIVE] calculate_metrics() ejecutado en background.");
            Ok(Value::Unit)
        }
        "normalize" => {
            if let Some(Value::Tensor(v)) = eval_args.first() {
                Ok(Value::Tensor(v + 10))
            } else {
                Err("normalize espera un Tensor".into())
            }
        }
        "compute" => {
            if let (Some(Value::Tensor(t)), Some(Value::Int(i))) =
                (eval_args.first(), eval_args.get(1))
            {
                Ok(Value::Tensor(t * i))
            } else {
                Err("compute espera (Tensor, Int)".into())
            }
        }
        _ => Err(format!(
            "Función no encontrada (ni usuario ni nativa): {}",
            func_name
        )),
    }
}
