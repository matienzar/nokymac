use super::{MemoryStats, Value, VmLimits};

pub(crate) fn call_builtin(
    func_name: &str,
    eval_args: Vec<Value>,
    stats: &mut MemoryStats,
    limits: &VmLimits,
) -> Result<Value, String> {
    crate::stdlib::call_stdlib(func_name, eval_args, stats, limits)
}
