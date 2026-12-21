//! Json Assistant 命令行工具入口。
//!
//! 用法示例：
//!   json-assistant beautify --input '{"a":1}' --indent '  '
//!   json-assistant minify --input '{"a":1}'
//!   json-assistant tree --input '{"a":1}'
//!   json-assistant table --input '[{"a":1}]'
//!   json-assistant query --input '{"a":[1,2]}' --expr '$.a[*]'
//!   json-assistant delete --input '{"a":1}' --paths '$.a'

use clap::{Parser, Subcommand, ValueEnum};
use json_assistant::{
    error::Result,
    processor::{beautify, delete, minify, to_table, to_tree},
    query::{query, QueryLanguage},
};

/// Json Assistant — Rust 版 JSON 处理工具（简化版：美化、压缩、树化、查询、表格化、删除）。
#[derive(Parser)]
#[command(name = "json-assistant")]
#[command(about = "JSON 处理命令行工具：美化、压缩、树化、查询、表格化、删除")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// JSON 美化（保留键顺序，支持 JSON5 输入）
    Beautify {
        #[arg(short, long, help = "JSON 文本")]
        input: String,
        #[arg(long, default_value = "  ", help = "缩进字符串，例如 '  ' 或 '\\t'")]
        indent: String,
    },
    /// JSON 压缩为单行（支持 JSON5 输入）
    Minify {
        #[arg(short, long, help = "JSON 文本")]
        input: String,
    },
    /// JSON 树化（以树形结构展示层级）
    Tree {
        #[arg(short, long, help = "JSON 文本")]
        input: String,
    },
    /// JSON 表格化（对象数组转表格，单对象转键值对表）
    Table {
        #[arg(short, long, help = "JSON 文本")]
        input: String,
    },
    /// JSON 查询（JSONPath / JMESPath）
    Query {
        #[arg(short, long, help = "JSON 文本")]
        input: String,
        #[arg(short, long, help = "查询表达式")]
        expr: String,
        #[arg(
            long,
            value_enum,
            default_value = "jsonpath",
            help = "查询语言：jsonpath / jmespath"
        )]
        lang: QueryLangCli,
    },
    /// JSON 删除（按 JSONPath 路径删除键或元素）
    Delete {
        #[arg(short, long, help = "JSON 文本")]
        input: String,
        #[arg(
            short,
            long,
            help = "要删除的 JSONPath 路径，逗号分隔，例如 $.a,$.b[0]"
        )]
        paths: String,
    },
}

#[derive(ValueEnum, Clone, Debug)]
enum QueryLangCli {
    Jsonpath,
    Jmespath,
}

fn main() {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(output) => println!("{output}"),
        Err(e) => {
            eprintln!("错误：{e}");
            std::process::exit(1);
        }
    }
}

fn run(command: Commands) -> Result<String> {
    match command {
        Commands::Beautify { input, indent } => beautify(&input, &indent),
        Commands::Minify { input } => minify(&input),
        Commands::Tree { input } => to_tree(&input),
        Commands::Table { input } => to_table(&input),
        Commands::Query { input, expr, lang } => {
            let language = match lang {
                QueryLangCli::Jsonpath => QueryLanguage::JsonPath,
                QueryLangCli::Jmespath => QueryLanguage::JmesPath,
            };
            query(&input, &expr, language)
        }
        Commands::Delete { input, paths } => delete(&input, &paths),
    }
}