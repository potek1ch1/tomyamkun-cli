use std::collections::BTreeMap;
use std::env;
use std::fs::File;
use std::io::prelude::*;

mod utils;

#[allow(dead_code)]
struct Config {
    filepath: String,
}

impl Config {
    #[allow(dead_code)]
    fn new(filepath: String) -> Config {
        Config { filepath }
    }
}

#[allow(dead_code)]
#[derive(Debug)]
enum Val {
    Null,
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    List(Vec<Val>),
    Inline(BTreeMap<String, Val>),
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = match interprete_args(args) {
        Ok(config) => config,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let content = match read_yaml(config.filepath) {
        Ok(contents) => contents,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    match utils::transfer_to_obj(content) {
        Ok(obj) => println!("{:#?}", obj),
        Err(err) => println!("{}", err),
    }
}

fn interprete_args(args: Vec<String>) -> Result<Config, String> {
    if args.len() < 3 {
        return Err(String::from("file not designed"));
    }
    let args = &args[2..];
    if let Some(filepath) = args.first() {
        return Ok(Config::new(filepath.clone()));
    };
    Err(String::from("file not designed"))
}

fn read_yaml(filepath: String) -> Result<String, String> {
    let mut f = File::open(filepath).map_err(|_| String::from("file not found"))?;

    let mut contents = String::new();
    f.read_to_string(&mut contents)
        .map_err(|_| String::from("something went wrong reading the file"))?;
    Ok(contents)
}
