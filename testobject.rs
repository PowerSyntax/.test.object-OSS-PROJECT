use serde_json::Value;
use std::{env,fs,process::ExitCode};
fn run(src:&str)->Result<usize,String>{
 let mut object=Value::Null;
 let mut count=0;
 for (i,line) in src.lines().enumerate(){
 let line=line.trim();
 if line.is_empty() || line.starts_with('#'){continue}
 let err=|msg:&str| format!("line {}: {}",i+1,msg);
 if let Some(raw)=line.strip_prefix("object "){
 object=serde_json::from_str(raw).map_err(|e|err(&e.to_string()))?;
 if !object.is_object(){return Err(err("expected object"))}
 }else if let Some(raw)=line.strip_prefix("expect "){
 let (path,expected)=raw.split_once(" == ").ok_or_else(||err("expected path == value"))?;
 let expected:Value=serde_json::from_str(expected).map_err(|e|err(&e.to_string()))?;
 let actual=object.pointer(path).ok_or_else(||err("missing path"))?;
 if actual!=&expected{return Err(err(&format!("{}: expected {}, got {}",path,expected,actual)))}
 count+=1;
 }else if let Some(path)=line.strip_prefix("exists "){
 if object.pointer(path).is_none(){return Err(err("missing path"))}
 count+=1;
 }else{return Err(err("unknown statement"))}
 }
 if count==0{return Err("no assertions".into())}
 Ok(count)
}
fn main()->ExitCode{
 let args:Vec<_>=env::args().collect();
 if args.len()==2 && args[1]=="--version"{println!("TestObject 0.1.0");return ExitCode::SUCCESS}
 if args.len()!=2 || args[1]=="--help"{println!("Usage: testobject FILE.test.object");return if args.len()==2{ExitCode::SUCCESS}else{ExitCode::from(2)}}
 if !args[1].ends_with(".test.object"){eprintln!("Expected .test.object file");return ExitCode::from(2)}
 match fs::read_to_string(&args[1]).map_err(|e|e.to_string()).and_then(|s|run(&s)){
 Ok(n)=>{println!("PASS: {} assertions",n);ExitCode::SUCCESS},
 Err(e)=>{eprintln!("FAIL: {}",e);ExitCode::FAILURE}
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn pass(){assert_eq!(run(r#"object {"a":1}
expect /a == 1
exists /a"#),Ok(2));}
 #[test] fn fail(){assert!(run(r#"object {"a":1}
expect /a == 2"#).is_err());}
 #[test] fn missing(){assert!(run("object {}\nexists /a").is_err());}
}
