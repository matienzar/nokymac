use nokymac::diagnostics::Diagnostic;
use nokymac::docgen;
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
    eprintln!("  build [--native] [--emit-c] [-o <bin>] <archivo.nk>: Compila Nokyma IR + Perceus a binario nativo AOT (-O3 SIMD).");
    eprintln!("  disasm <archivo.nk>                                : Compila a bytecode y muestra el desensamblado.");
    eprintln!("  check-config [--json] <dir_config> <stage>         : Valida fusión y tipos entre default.json y <stage>.json en CI/CD.");
    eprintln!("  pkg <keygen|sign|verify> [opciones]                : Firma Ed25519 y auditoría Zero-Trust de paquetes .nk.");
    eprintln!("  doc [--out <dir>] [<ruta_nk_o_dir>]                : Autogenera portal HTML, OpenAPI 3.1 y referencias API.");
    eprintln!("  mcp                                                : Inicia el servidor Model Context Protocol (JSON-RPC 2.0 stdio).");
}

fn handle_pkg_subcommand(args: &[String]) {
    let Some(sub) = args.first().map(|s| s.as_str()) else {
        eprintln!("Uso: nokymac pkg <keygen | sign | verify> ...");
        process::exit(1);
    };
    match sub {
        "keygen" => {
            let mut seed_opt: Option<String> = None;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--seed" {
                    i += 1;
                    seed_opt = args.get(i).cloned();
                }
                i += 1;
            }
            match nokymac::pkg::generate_ed25519_keypair(seed_opt.as_deref()) {
                Ok((sk, pk)) => {
                    println!("{{\"public_key\":\"{}\",\"secret_key\":\"{}\"}}", pk, sk);
                }
                Err(e) => {
                    eprintln!("❌ Error generando claves Ed25519: {}", e);
                    process::exit(1);
                }
            }
        }
        "sign" => {
            let mut entry: Option<String> = None;
            let mut name = String::from("unnamed-pkg");
            let mut version = String::from("0.1.0");
            let mut key: Option<String> = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--name" => {
                        i += 1;
                        if let Some(v) = args.get(i) {
                            name = v.clone();
                        }
                    }
                    "--version" => {
                        i += 1;
                        if let Some(v) = args.get(i) {
                            version = v.clone();
                        }
                    }
                    "--key" => {
                        i += 1;
                        key = args.get(i).cloned();
                    }
                    p if !p.starts_with('-') => entry = Some(p.to_string()),
                    other => {
                        eprintln!("❌ Opción desconocida en 'pkg sign': {}", other);
                        process::exit(1);
                    }
                }
                i += 1;
            }
            let (Some(entry_file), Some(seed_hex)) = (entry, key) else {
                eprintln!("Uso: nokymac pkg sign <entry.nk> --name <pkg> --version <ver> --key <secret_hex>");
                process::exit(1);
            };
            match nokymac::pkg::sign_package_ed25519(
                Path::new(&entry_file),
                &name,
                &version,
                &seed_hex,
            ) {
                Ok(m) => {
                    println!(
                        "✅ Paquete '{}@{}' firmado con Ed25519 (ast_sha256={}, pure={}).",
                        m.name, m.version, m.ast_sha256, m.pure_computation
                    );
                }
                Err(e) => {
                    eprintln!("❌ {}", e);
                    process::exit(1);
                }
            }
        }
        "verify" => {
            let mut entry: Option<String> = None;
            let mut pubkey: Option<String> = None;
            let mut allow_caps: Option<Vec<String>> = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--pubkey" => {
                        i += 1;
                        pubkey = args.get(i).cloned();
                    }
                    "--allow-caps" => {
                        i += 1;
                        if let Some(csv) = args.get(i) {
                            allow_caps = Some(
                                csv.split(',')
                                    .map(|s| s.trim().to_string())
                                    .filter(|s| !s.is_empty())
                                    .collect(),
                            );
                        }
                    }
                    p if !p.starts_with('-') => entry = Some(p.to_string()),
                    other => {
                        eprintln!("❌ Opción desconocida en 'pkg verify': {}", other);
                        process::exit(1);
                    }
                }
                i += 1;
            }
            let Some(entry_file) = entry else {
                eprintln!("Uso: nokymac pkg verify <entry.nk> [--pubkey <hex>] [--allow-caps PURE_COMPUTATION|Cap1,Cap2]");
                process::exit(1);
            };
            match nokymac::pkg::verify_package_entry(
                Path::new(&entry_file),
                pubkey.as_deref(),
                None,
                allow_caps.as_deref(),
            ) {
                Ok(m) => {
                    println!(
                        "✅ Paquete '{}@{}' verificado criptográficamente (pubkey={}, ast_sha256={}, pure={}).",
                        m.name, m.version, m.pubkey, m.ast_sha256, m.pure_computation
                    );
                }
                Err(e) => {
                    eprintln!("❌ {}", e);
                    process::exit(1);
                }
            }
        }
        other => {
            eprintln!("❌ Subcomando 'pkg' desconocido: {}", other);
            process::exit(1);
        }
    }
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
    if command == "pkg" {
        handle_pkg_subcommand(&args[2..]);
        return;
    }
    if command == "mcp" {
        if let Err(e) = mcp::run_stdio_server() {
            eprintln!("❌ Error en servidor MCP: {}", e);
            process::exit(1);
        }
        return;
    }

    if command == "check-config" {
        let mut json_mode = false;
        let mut positional = Vec::new();
        for arg in &args[2..] {
            if arg == "--json" {
                json_mode = true;
            } else if arg.starts_with("--") {
                eprintln!("❌ Opción desconocida para 'check-config': {}", arg);
                process::exit(1);
            } else {
                positional.push(arg.as_str());
            }
        }
        if positional.len() != 2 {
            eprintln!("Uso: nokymac check-config [--json] <dir_config> <stage>");
            process::exit(1);
        }
        let cfg_dir = positional[0];
        let stage = positional[1];
        let mut fcap = match nokymac::stdlib::caps::FsCapData::new_sandbox(cfg_dir) {
            Ok(c) => c,
            Err(e) => {
                let diag = Diagnostic::error("config", cfg_dir, e, None, None);
                emit_diagnostic(&diag, json_mode);
                process::exit(1);
            }
        };
        fcap.read_only = true;

        match nokymac::stdlib::config::load_and_validate_stage_config(&fcap, None, stage, true) {
            Ok(cfg) => {
                let diag = Diagnostic::ok(
                    &format!("{}/{}.json", cfg_dir, stage),
                    &format!(
                        "Configuración del stage '{}' validada sin conflictos de tipos sobre default.json ({} secciones raíz).",
                        cfg.stage,
                        cfg.root.len()
                    ),
                );
                emit_diagnostic(&diag, json_mode);
                return;
            }
            Err(e) => {
                let diag = Diagnostic::error(
                    "config",
                    &format!("{}/{}.json", cfg_dir, stage),
                    e,
                    None,
                    None,
                );
                emit_diagnostic(&diag, json_mode);
                process::exit(1);
            }
        }
    }

    if command == "doc" {
        let mut out_dir = String::from("docs/api");
        let mut target_path = String::from("demo");
        let mut target_set = false;
        let mut idx = 2;
        while idx < args.len() {
            match args[idx].as_str() {
                "--out" => {
                    idx += 1;
                    out_dir = args.get(idx).cloned().unwrap_or_else(|| {
                        eprintln!("❌ '--out' requiere un directorio de salida.");
                        process::exit(1);
                    });
                }
                other if other.starts_with("--") => {
                    eprintln!("❌ Opción desconocida para 'doc': {}", other);
                    process::exit(1);
                }
                p => {
                    if !target_set {
                        target_path = p.to_string();
                        target_set = true;
                    } else {
                        eprintln!("❌ Argumento extra inesperado en 'doc': {}", p);
                        process::exit(1);
                    }
                }
            }
            idx += 1;
        }

        match docgen::generate_api_docs(Path::new(&target_path), Path::new(&out_dir)) {
            Ok(summary) => {
                println!(
                    "✅ Documentación API y Corpus LLM generados en '{}': {} módulos, {} endpoints OpenAPI 3.1, {} primitivas stdlib, {} doctests compilados, {} ejemplos JSONL.",
                    summary.out_dir.display(),
                    summary.modules_documented,
                    summary.endpoints_discovered,
                    summary.stdlib_primitives,
                    summary.doctests_verified,
                    summary.llm_training_pairs
                );
                return;
            }
            Err(e) => {
                eprintln!("❌ {}", e);
                process::exit(1);
            }
        }
    }

    if args.len() < 3 {
        print_usage();
        process::exit(1);
    }

    let mut json_mode = false;
    let mut with_docs = false;
    let mut use_ir_vm = false;
    let mut emit_c_only = false;
    let mut output_path: Option<String> = None;
    let mut limits = vm::VmLimits::default();
    let mut filename: Option<String> = None;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--with-docs" => with_docs = true,
            "--ir" => use_ir_vm = true,
            "--native" => {}
            "--emit-c" => emit_c_only = true,
            "-o" | "--out" => {
                i += 1;
                let out = args.get(i).cloned().unwrap_or_else(|| {
                    eprintln!("❌ '-o' requiere una ruta de salida.");
                    process::exit(1);
                });
                output_path = Some(out);
            }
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
            other if other.starts_with('-') => {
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

    if !matches!(command, "check" | "inspect" | "run" | "build" | "disasm") {
        eprintln!(
            "❌ Comando desconocido: {}. Usa 'check', 'inspect', 'run', 'build', 'disasm', 'check-config', 'doc' o 'mcp'.",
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
        match (json_mode, with_docs) {
            (true, false) => println!("{}", manifest.to_json()),
            (true, true) => println!("{}", manifest.to_json_with_docs()),
            (false, false) => print!("{}", manifest.to_compact_text()),
            (false, true) => print!("{}", manifest.to_compact_text_with_docs()),
        }
        return;
    }

    // 3. Lowering & Perceus Optimizer
    let mut lowerer = lower::LoweringContext::new();
    let mut ir_module = lowerer.lower_program(&ast);
    perceus::PerceusPass::transform_module(&mut ir_module);

    if command == "build" {
        if emit_c_only {
            match nokymac::codegen::emit_c11_program(&ir_module) {
                Ok(c_src) => {
                    if let Some(out_file) = output_path {
                        if let Err(e) = std::fs::write(&out_file, c_src) {
                            eprintln!("❌ Error escribiendo '{}': {}", out_file, e);
                            process::exit(1);
                        }
                        println!("✅ Código C11 AOT emitido en '{}'.", out_file);
                    } else {
                        print!("{}", c_src);
                    }
                    return;
                }
                Err(e) => {
                    eprintln!("❌ {}", e);
                    process::exit(1);
                }
            }
        }

        let default_bin = Path::new(&filename)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("a.out")
            .to_string();
        let target_bin = output_path.unwrap_or(default_bin);
        match nokymac::codegen::compile_native_binary(&ir_module, Path::new(&target_bin), None) {
            Ok(rep) => {
                println!(
                    "✅ Binario nativo AOT compilado en '{}' ({}, {} bytes C11 + Perceus + SIMD).",
                    rep.output_path.display(),
                    rep.compiler_used,
                    rep.c_bytes
                );
                return;
            }
            Err(e) => {
                eprintln!("❌ {}", e);
                process::exit(1);
            }
        }
    }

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