use std::env;
use std::fs;
use std::process::ExitCode;

const THZ_VERSION: &str = env!("CARGO_PKG_VERSION");

fn print_help() {
    println!("THZ-LANG Rust CLI (v{THZ_VERSION})");
    println!("Uso:");
    println!("  thz-rs --versao | --version     Exibe a versão");
    println!("  thz-rs --ajuda  | --help        Exibe esta ajuda");
    println!("  thz-rs check <arquivo.thz>      Análise léxica, sintática e semântica");
    println!("  thz-rs run   <arquivo.thz>      Executa programa na VM nativa Rust");
    println!("  thz-rs audit <arquivo.thz>      Auditoria de governança e contratos");
    println!("  thz-rs fmt   <arquivo.thz>      Formata código fonte THZ");
    println!("  thz-rs doc   <arquivo.thz>      Gera documentação Markdown");
    println!("  thz-rs ir    <arquivo.thz>      Emite representação intermediária");
    println!("  thz-rs dsl   <arquivo.thz>      Emite versão canônica em DSL/<nome>.thz");
}

fn read_source(args: &[String], cmd: &str) -> Result<(String, String), ExitCode> {
    let Some(path) = args.get(1) else {
        eprintln!("Uso: thz-rs {cmd} <arquivo.thz>");
        return Err(ExitCode::from(2));
    };
    match fs::read_to_string(path) {
        Ok(src) => Ok((path.clone(), src)),
        Err(e) => {
            eprintln!("Erro ao ler '{path}': {e}");
            Err(ExitCode::FAILURE)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("--ajuda" | "-h" | "ajuda" | "help" | "--help") => {
            print_help();
            ExitCode::SUCCESS
        }
        Some("--versao" | "-v" | "versao" | "version" | "--version") => {
            println!("thz-rs {THZ_VERSION}");
            ExitCode::SUCCESS
        }
        Some("check") => {
            let Ok((path, src)) = read_source(&args, "check") else {
                return ExitCode::FAILURE;
            };
            let diags = thz_core::check(&src);
            if diags.is_empty() {
                if let Ok(Some(dsl_path)) = thz_core::emit_canonical_dsl(std::path::Path::new(&path), &src) {
                    println!("[DSL] Versão canônica emitida em {}", dsl_path.display());
                }
                println!("[OK] {path} (0 erros)");
                ExitCode::SUCCESS
            } else {
                for d in &diags {
                    eprintln!("[{}][Linha {}:{}] {}", d.severity, d.line, d.col, d.message);
                }
                ExitCode::FAILURE
            }
        }
        Some("run") => {
            let Ok((path, src)) = read_source(&args, "run") else {
                return ExitCode::FAILURE;
            };
            let _ = thz_core::emit_canonical_dsl(std::path::Path::new(&path), &src);
            match thz_core::run_native(&src) {
                Ok(lines) => {
                    for line in lines {
                        println!("{line}");
                    }
                    ExitCode::SUCCESS
                }
                Err(d) => {
                    eprintln!("[{}][Linha {}:{}] {}", d.severity, d.line, d.col, d.message);
                    ExitCode::FAILURE
                }
            }
        }
        Some("audit") => {
            let Ok((_, src)) = read_source(&args, "audit") else {
                return ExitCode::FAILURE;
            };
            for line in thz_core::audit(&src) {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Some("fmt") => {
            let Ok((_, src)) = read_source(&args, "fmt") else {
                return ExitCode::FAILURE;
            };
            print!("{}", thz_core::fmt_source(&src));
            ExitCode::SUCCESS
        }
        Some("doc") => {
            let Ok((_, src)) = read_source(&args, "doc") else {
                return ExitCode::FAILURE;
            };
            print!("{}", thz_core::docgen(&src));
            ExitCode::SUCCESS
        }
        Some("ir") => {
            let Ok((_, src)) = read_source(&args, "ir") else {
                return ExitCode::FAILURE;
            };
            print!("{}", thz_core::emit_ir(&src));
            ExitCode::SUCCESS
        }
        Some("dsl") => {
            let Ok((path, src)) = read_source(&args, "dsl") else {
                return ExitCode::FAILURE;
            };
            match thz_core::emit_canonical_dsl(std::path::Path::new(&path), &src) {
                Ok(Some(dsl_path)) => {
                    println!("[DSL] Versão canônica emitida em {}", dsl_path.display());
                    ExitCode::SUCCESS
                }
                Ok(None) => {
                    println!("[DSL] {path} já está em sintaxe canônica.");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Erro ao emitir DSL canônica para '{path}': {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Some(cmd) => {
            eprintln!("Comando desconhecido: {cmd}");
            print_help();
            ExitCode::from(2)
        }
    }
}
