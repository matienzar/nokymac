use super::Value;

pub(crate) fn call_builtin(func_name: &str, eval_args: &[Value]) -> Result<Value, String> {
    crate::stdlib::call_stdlib(func_name, eval_args)
}
