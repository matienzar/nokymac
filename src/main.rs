use nokymac::frontend::{lexer, parser};
use nokymac::ir::{self, lower, perceus};
use nokymac::runtime::vm;
use nokymac::semantic::typecheck;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Uso: nokymac [check | run] <archivo.nk>");
        eprintln!("  check : Analiza la sintaxis, tipos y contratos Share-Nothing.");
        eprintln!("  run   : Ejecuta el archivo en la Nokyma VM.");
        process::exit(1);
    }

    let command = &args[1];
    let filename = &args[2];

    let source_code = fs::read_to_string(filename).unwrap_or_else(|err| {
        eprintln!("❌ Error leyendo el archivo '{}': {}", filename, err);
        process::exit(1);
    });

    // 1. Frontend: Lexer & Parser
    let tokens = lexer::tokenize(&source_code).unwrap_or_else(|(msg, _)| {
        eprintln!("❌ Error Léxico: {}", msg);
        process::exit(1);
    });

    let mut parser = parser::Parser::new(tokens);
    let ast = parser.parse_program().unwrap_or_else(|err| {
        eprintln!("❌ Error Sintáctico: {} (cerca del byte {:?})", err.message, err.span);
        process::exit(1);
    });

    // 2. Type Checker & Share-Nothing Guard
    let mut checker = typecheck::TypeChecker::new();
    if let Err(e) = checker.check_program(&ast) {
        eprintln!("❌ Error de Tipos: {} (cerca del byte {:?})", e.message, e.span);
        process::exit(1);
    }

    if command == "check" {
        println!("✅ Análisis superado. Tipos, memoria concurrente y contratos validados.");
        return;
    }

    if command != "run" {
        eprintln!("❌ Comando desconocido: {}. Usa 'check' o 'run'.", command);
        process::exit(1);
    }

    // 3. Lowering & Perceus Optimizer
    let mut lowerer = lower::LoweringContext::new();
    let mut ir_module: ir::IrModule = lowerer.lower_program(&ast);
    perceus::PerceusPass::transform_module(&mut ir_module);

    // 4. Nokyma VM
    println!("🚀 Nokyma VM: Ejecutando '{}'...\n", filename);
    let mut runtime = vm::VirtualMachine::new(&ir_module);

    // Buscamos la función de entrada 'main'
    let main_func = ir_module.functions.iter().find(|f| f.name == "main").unwrap_or_else(|| {
        eprintln!("❌ Error de Linkado: No se encontró la función 'main'");
        process::exit(1);
    });

    // Mock: Le inyectamos el Tensor inicial si lo pide
    let input_args = if main_func.params.is_empty() { vec![] } else { vec![vm::Value::Tensor(100)] };

    match runtime.execute_function(main_func, input_args) {
        Ok(result) => {
            println!("\n✅ Proceso completado.");
            println!(">> RESULTADO FINAL: {:?}", result);
        }
        Err(e) => {
            eprintln!("\n🚨 PANIC VM: {}", e);
            process::exit(1);
        }
    }
}