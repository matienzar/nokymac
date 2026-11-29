use super::concurrency::ChannelHandle;
use super::Value;

fn format_value(val: &Value) -> String {
    match val {
        Value::Int(v) => v.to_string(),
        Value::Float(v) => v.to_string(),
        Value::Bool(v) => v.to_string(),
        Value::String(s) => s.clone(),
        Value::Tensor(v) => format!("Tensor({})", v),
        Value::Unit => "()".into(),
        Value::List(items) => {
            let parts: Vec<String> = items.iter().map(format_value).collect();
            format!("[{}]", parts.join(", "))
        }
        Value::Channel(_) => "Channel(<open>)".into(),
        Value::Enum {
            enum_name,
            variant,
            args,
        } => {
            if args.is_empty() {
                format!("{}::{}", enum_name, variant)
            } else {
                let parts: Vec<String> = args.iter().map(format_value).collect();
                format!("{}::{}({})", enum_name, variant, parts.join(", "))
            }
        }
        Value::Struct { name, fields } => {
            let mut entries: Vec<(&String, &Value)> = fields.iter().collect();
            entries.sort_by_key(|(k, _)| *k);
            let parts: Vec<String> = entries
                .into_iter()
                .map(|(k, v)| format!("{}: {}", k, format_value(v)))
                .collect();
            format!("{} {{ {} }}", name, parts.join(", "))
        }
    }
}

pub(crate) fn call_builtin(func_name: &str, eval_args: &[Value]) -> Result<Value, String> {
    match func_name {
        "print" => {
            if let Some(val) = eval_args.first() {
                println!("{}", format_value(val));
                Ok(Value::Unit)
            } else {
                Err("print espera 1 argumento".into())
            }
        }
        "to_string" => {
            if let Some(val) = eval_args.first() {
                Ok(Value::String(format_value(val)))
            } else {
                Err("to_string espera 1 argumento".into())
            }
        }
        "to_int" => match eval_args.first() {
            Some(Value::Int(i)) => Ok(Value::Int(*i)),
            Some(Value::Float(f)) => Ok(Value::Int(*f as i64)),
            Some(Value::Bool(b)) => Ok(Value::Int(if *b { 1 } else { 0 })),
            Some(Value::String(s)) => s
                .trim()
                .parse::<i64>()
                .map(Value::Int)
                .map_err(|_| format!("No se pudo convertir '{}' a Int", s)),
            _ => Err("to_int espera Int, Float, Bool o String".into()),
        },
        "to_float" => match eval_args.first() {
            Some(Value::Float(f)) => Ok(Value::Float(*f)),
            Some(Value::Int(i)) => Ok(Value::Float(*i as f64)),
            Some(Value::String(s)) => s
                .trim()
                .parse::<f64>()
                .map(Value::Float)
                .map_err(|_| format!("No se pudo convertir '{}' a Float", s)),
            _ => Err("to_float espera Int, Float o String".into()),
        },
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
