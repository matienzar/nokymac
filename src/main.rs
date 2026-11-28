use nokymac::lexer;
use nokymac::lower;
use nokymac::parser;
use nokymac::perceus;
use nokymac::vm;

fn main() {
    println!("--- Nokymac Compiler (Pipeline Completo y Máquina Virtual) ---");

    // Hemos devuelto el 'unique' para que pase el Type Checker.
    let source_code = r#"
        fn process(unique data: Tensor) -> unique Tensor
        {
            spawn data |> calculate_metrics
            let res = data |> normalize |> compute(42)
            return res
        }
    "#;

    // 1. Lexer & Parser
    let tokens = lexer::tokenize(source_code).unwrap();
    let mut parser = parser::Parser::new(tokens);
    let ast = parser.parse_program().unwrap();

    // 2. Type Checker
    let mut checker = nokymac::typecheck::TypeChecker::new();
    if let Err(e) = checker.check_program(&ast) {
        eprintln!("❌ Error de Tipos: {} (cerca del byte {:?})", e.message, e.span);
        return; 
    }

    // 3. Lowering
    let mut lowerer = lower::LoweringContext::new();
    let mut ir_module = lowerer.lower_program(&ast);

    // 4. Perceus (Gestión de Memoria)
    perceus::PerceusPass::transform_module(&mut ir_module);

    // ==========================================
    // 5. MÁQUINA VIRTUAL (Ejecución real)
    // ==========================================
    println!("\n[4] Iniciando Máquina Virtual (Nokyma VM)...");
    let mut runtime = vm::VirtualMachine::new();

    // Buscamos la función 'process'
    let main_func = ir_module.functions.iter().find(|f| f.name == "process").unwrap();

    // Simulamos inyectar un Tensor con valor base '100'
    let input_tensor = vm::Value::Tensor(100);
    println!(">> Invocando `process(Tensor(100))`\n");

    match runtime.execute_function(main_func, vec![input_tensor]) {
        Ok(result) => {
            println!("\n✅ Ejecución finalizada con éxito.");
            println!(">> RESULTADO FINAL: {:?}", result);
        }
        Err(e) => eprintln!("❌ Panic en la VM: {}", e),
    }
}