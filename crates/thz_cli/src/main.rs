use std::env;
use std::fs;
use std::process::ExitCode;
use thz_core::{tokenize_basic, THZ_VERSION};

fn print_help() {
    println!("THZ-LANG Rust CLI (v{THZ_VERSION})");
    println!("Uso:");
    println!("  thz-rs --versao | --version     Exibe a versão");
    println!("  thz-rs --ajuda  | --help        Exibe esta ajuda");
    println!("  thz-rs check <arquivo.thz>      Executa verificação léxica básica");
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
            let Some(path) = args.get(1) else {
                eprintln!("Uso: thz-rs check <arquivo.thz>");
                return ExitCode::from(2);
            };
            let source = match fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("Erro ao ler '{path}': {e}");
                    return ExitCode::FAILURE;
                }
            };
            match tokenize_basic(&source) {
                Ok(tokens) => {
                    println!("[OK] {path} ({} tokens)", tokens.len());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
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
