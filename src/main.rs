use nokymac::diagnostics::Diagnostic;
use nokymac::frontend::loader;
use nokymac::ir::{lower, perceus};
use nokymac::mcp;
use nokymac::runtime::{bytecode, vm};
use nokymac::semantic::typecheck;
use std::env;
use std::path::Path;
use std::process;

fn print_usage() {
    eprintln!("Uso: nokymac <comando> [opciones] [archivo.nk]");
    eprintln!("  check [--json] <archivo.nk>                        : Valida módulos, interfaces, tipos, linealidad y contratos.");
    eprintln!("  inspect [--json] <archivo.nk>                      : Extrae el Manifiesto AI-First (interfaces, contratos y capacidades).");
    eprintln!("  run [--ir] [--max-steps N] [--max-alloc N] <f.nk>  : Ejecuta en Bytecode VM (o --ir) con cuotas opcionales.");
    eprintln!("  disasm <archivo.nk>                                : Compila a bytecode y muestra el desensamblado.");
    eprintln!("  mcp                                                : Inicia el servidor Model Context Protocol (JSON-RPC 2.0 stdio).");
}

fn emit_diagnostic(diag: &Diagnostic, json_mode: bool) {
    if json_mode {
        println!("{}", diag.to_json());
    } else if diag.ok {
        println!("{}", diag.format_human());
    } else {
        eprintln!("{}", diag.format_human());
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        process::exit(1);
    }

    let command = args[1].as_str();
    if command == "mcp" {
        if let Err(e) = mcp::run_stdio_server() {
            eprintln!("❌ Error en servidor MCP: {}", e);
            process::exit(1);
        }
        return;
    }

    if args.len() < 3 {
        print_usage();
        process::exit(1);
    }

    let mut json_mode = false;
    let mut use_ir_vm = false;
    let mut limits = vm::VmLimits::default();
    let mut filename: Option<String> = None;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--ir" => use_ir_vm = true,
            "--max-steps" => {
                i += 1;
                let val = args.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or_else(|| {
                    eprintln!("❌ '--max-steps' requiere un entero positivo.");
                    process::exit(1);
                });
                limits.max_steps = Some(val);
            }
            "--max-alloc" => {
                i += 1;
                let val = args.get(i).and_then(|s| s.parse::<usize>().ok()).unwrap_or_else(|| {
                    eprintln!("❌ '--max-alloc' requiere un entero positivo.");
                    process::exit(1);
                });
                limits.max_collection_items = Some(val);
            }
            other if other.starts_with("--") => {
                eprintln!("❌ Opción desconocida: {}", other);
                print_usage();
                process::exit(1);
            }
            path => {
                if filename.is_none() {
                    filename = Some(path.to_string());
                } else {
                    eprintln!("❌ Argumento inesperado: {}", path);
                    print_usage();
                    process::exit(1);
                }
            }
        }
        i += 1;
    }

    let filename = match filename {
        Some(f) => f,
        None => {
            print_usage();
            process::exit(1);
        }
    };

    if !matches!(command, "check" | "inspect" | "run" | "disasm") {
        eprintln!(
            "❌ Comando desconocido: {}. Usa 'check', 'inspect', 'run', 'disasm' o 'mcp'.",
            command
        );
        print_usage();
        process::exit(1);
    }

    // 1. Frontend: Carga multi-archivo (import) + Lexer + Parser
    let (ast, entry_source) = match loader::load_program_from_file(Path::new(&filename)) {
        Ok(res) => res,
        Err(err) => {
            let diag = Diagnostic::error(
                err.phase,
                &err.file.display().to_string(),
                err.message,
                err.source.as_deref(),
                err.span.as_ref(),
            );
            emit_diagnostic(&diag, json_mode);
            process::exit(1);
        }
    };

    // 2. Type Checker, Interfaces, Linealidad y Share-Nothing Guard
    let mut checker = typecheck::TypeChecker::new();
    if let Err(e) = checker.check_program(&ast) {
        let diag = Diagnostic::error(
            "typecheck",
            &filename,
            e.message,
            Some(&entry_source),
            Some(&e.span),
        );
        emit_diagnostic(&diag, json_mode);
        process::exit(1);
    }

    if command == "check" {
        let diag = Diagnostic::ok(
            &filename,
            "Análisis superado. Módulos, interfaces, tipos, memoria lineal, concurrencia y contratos validados.",
        );
        emit_diagnostic(&diag, json_mode);
        return;
    }

    if command == "inspect" {
        let manifest = mcp::inspect_program(&filename, &ast);
        if json_mode {
            println!("{}", manifest.to_json());
        } else {
            print!("{}", manifest.to_compact_text());
        }
        return;
    }

    // 3. Lowering & Perceus Optimizer
    let mut lowerer = lower::LoweringContext::new();
    let mut ir_module = lowerer.lower_program(&ast);
    perceus::PerceusPass::transform_module(&mut ir_module);

    if command == "disasm" {
        match bytecode::BytecodeCompiler::compile_module(&ir_module) {
            Ok(compiled) => {
                print!("{}", bytecode::disassemble(&compiled));
                return;
            }
            Err(e) => {
                eprintln!("❌ Error compilando a bytecode: {}", e);
                process::exit(1);
            }
        }
    }

    // 4. Ejecución (Bytecode VM por defecto, o VM IR de referencia con --ir)
    let main_func = ir_module.functions.iter().find(|f| f.name == "main").unwrap_or_else(|| {
        eprintln!("❌ Error de Linkado: No se encontró la función 'main'");
        process::exit(1);
    });

    let input_args = if main_func.params.is_empty() {
        vec![]
    } else {
        vec![vm::Value::Tensor(100)]
    };

    if use_ir_vm {
        println!("🚀 Nokyma IR VM (referencia): Ejecutando '{}'...\n", filename);
        let mut runtime = vm::VirtualMachine::new(&ir_module).with_limits(limits);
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
    } else {
        let compiled = bytecode::BytecodeCompiler::compile_module(&ir_module).unwrap_or_else(|e| {
            eprintln!("❌ Error compilando a bytecode: {}", e);
            process::exit(1);
        });
        println!("⚡ Nokyma Bytecode VM v1.0: Ejecutando '{}'...\n", filename);
        let mut runtime = bytecode::BytecodeVm::new(compiled).with_limits(limits);
        match runtime.execute_function("main", input_args) {
            Ok(result) => {
                println!("\n✅ Proceso completado.");
                println!(">> RESULTADO FINAL: {:?}", result);
            }
            Err(e) => {
                eprintln!("\n🚨 PANIC BYTECODE VM: {}", e);
                process::exit(1);
            }
        }
    }
}