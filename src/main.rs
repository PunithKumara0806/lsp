use std::fs::File;
use std::str::FromStr;
use std::io::{self, Error, ErrorKind};
use std::io::{Write, Read, Result,Stdin};
use serde_json::Value;
use serde::{Deserialize,Serialize};
mod types;

use crate::types::*;


#[derive(Debug)]
struct Header {
    content_length:usize,
    /*others maybe*/
}

fn bad_message(){
    todo!("never");
}

fn log_info(f :&mut File,s:&str){
    f.write_all(b"\n----------------------------------------------------\n");
    f.write_all(s.as_bytes());
    f.flush();
}

fn parseHeader(stdin: &mut Stdin) -> Result<Header>{
    let mut line = String::new();
    stdin.read_line(&mut line);
    let mut iter = line.split_whitespace();
    if( Some("Content-Length:") != iter.next()){
        bad_message();
        return Err(Error::new(ErrorKind::UnexpectedEof,"Content-Length not found"));
    }
    let mut header = Header{content_length:0};
    if let Some(x) = iter.next() {
        header.content_length = x.parse().unwrap();
    }else{
        bad_message();
        return Err(Error::new(ErrorKind::UnexpectedEof,"Content-Length not found"));
    }
    // empty line 
    stdin.read_line(&mut line);
    Ok(header)
}

fn processMessage(stdin: &mut Stdin, log_file: &mut File, data_log_file: &mut File) -> std::io::Result<()>{
    let header = parseHeader(stdin)?;
    //TODO: make it dynamic
    let mut buffer = Vec::new();
    buffer.resize(header.content_length,0);
    stdin.read_exact(&mut buffer).unwrap();
    log_info(data_log_file,&format!("<\n{}\n",(String::from_utf8((buffer.as_slice()).to_vec()).unwrap())));
    let msg:MessageEnum = serde_json::from_slice(&buffer.as_slice())?;
    match msg {
        MessageEnum::Request(request) => {
            processRequest(request,stdin,log_file,data_log_file)?;
        }
        MessageEnum::Notify(notif) => {
            log_info(log_file,&format!("notified of {}",notif.getMethod()));
            match notif.getMethod().as_str() {
                "textDocument/didOpen" => {
                    if let Some(Value::Object(param)) = notif.getParams() {
                        log_info(log_file,&format!("param : {:?}\n",param));
                        let text_document:TextDocumentItem = serde_json::from_value(param["textDocument"].clone())?;
                    }else{
                    //empty file
                    }
                },
                "textDocument/didChange" => {
                },
                "shutdown" => {
                }
                &_ => todo!("not implemented for this notification")
            }
        }
    }
    Ok(())
}

fn processRequest(res: RequestMessage, stdin: &mut Stdin, log_file: &mut File, data_log_file: &mut File) -> std::io::Result<()>{
    // type of request
    log_info(log_file,&format!("Request : {}\n",res.getMethod()));
    match res.getMethod().as_str() {
        "initialize" => {
            let param = serde_json::from_value::<InitializeParam>(res.getParam())?;
            respond_initialize(stdin,res.getId(),param,log_file,data_log_file)?;
        }
        "textDocument/completion" | "completionItem/resolve" => {
            let param = serde_json::from_value::<CompletionParam>(res.getParam())?;
            respond_completion(res.getId(),param,log_file,data_log_file)?;
        }
        &_ => {}
    }
    Ok(())
}

fn write_message(out: &mut impl Write, msg: &str) -> std::io::Result<()> {
    out.write_all(&format!("Content-Length: {}\r\n\r\n",msg.len()).into_bytes())?;
    out.write_all(msg.as_bytes())?;
    out.flush();
    Ok(())
}

fn respond_initialize( stdin: &mut Stdin, id: RequestId, param: InitializeParam,log_file: &mut File,data_log_file: &mut File) -> std::io::Result<()> {
    let mut stdout = std::io::stdout();
    let id = ResponseId::from(id);
    let res = ResponseMessage::with_response(id,ResponseEnum::Initialize(Default::default()));
    let json_res = serde_json::to_string(&res)?;
    write_message(&mut stdout,&json_res)?;
    log_info(log_file,&format!("sent response : {:?} - {}\n",res,&json_res));
    log_info(data_log_file,&format!("->\n{}\n",&json_res));
    //read initialized notification
    log_info(log_file,&format!("read initialize notification\n"));
    let header = parseHeader(stdin)?;
    let mut buffer = Vec::new();
    buffer.resize(header.content_length,0);
    let read = stdin.read_exact(&mut buffer).unwrap();
    let notif:Notification = serde_json::from_slice(&buffer).unwrap();
    if notif.isMethod("initialized") {
        log_info(log_file,"client: sent initialized notification");
    }else {
        return Err(Error::new(ErrorKind::Other,"Did not receive initialized notification after initialize result"));
    }
    Ok(())
}

fn respond_completion(id: RequestId, param: CompletionParam, log_file: &mut File, data_log_file: &mut File) -> std::io::Result<()>{
    let mut stdout = std::io::stdout();
    let id = ResponseId::from(id);
    let res = ResponseMessage::with_response(id,ResponseEnum::Completion(vec![
            CompletionItem{label:String::from("Hello world"), documentation:String::from("Its hello world duh")},
            CompletionItem{label:String::from("Hello today"), documentation:String::from("Its hello today duh")},
            CompletionItem{label:String::from("Hello tomorrow"), documentation:String::from("Its hello tomorrow duh")},

    ]));
    let json_res = serde_json::to_string(&res)?;
    write_message(&mut stdout,&json_res)?;
    log_info(log_file,&format!("sent response : {:?} - {}\n",res,&json_res));
    log_info(data_log_file,&format!("->\n{}\n",&json_res));
    Ok(())
}


fn main() -> std::io::Result<()> {
    let mut stdin = io::stdin();
    let exist = std::fs::exists("/home/punith2/dev/lsp/log")?;
    if !exist {
        std::fs::create_dir("log")?;
    }
    let mut log_file = File::create("/home/punith2/dev/lsp/log/log.txt")?;
    let mut data_log_file = File::create("/home/punith2/dev/lsp/log/data_log.txt")?;
    loop{
        processMessage(&mut stdin,&mut log_file,&mut data_log_file)?;
    }
     Ok(())
}
