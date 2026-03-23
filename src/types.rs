use serde::{Deserialize,Serialize};
use serde_repr::{Deserialize_repr,Serialize_repr};
use serde_json::Value;
use std::collections::HashMap;
use std::vec::Vec;
use std::fmt;

#[derive(Debug,Deserialize,Serialize)]
#[serde(untagged)]
pub enum ResponseId {
    Int(i32),
    Str(String),
    Null,
}

impl ResponseId {
    pub fn from_i32(id:i32) -> ResponseId {
        ResponseId::Int(id)
    }
    pub fn from_string(str:String) -> ResponseId {
        ResponseId::Str(str)
    }
    pub fn from(id:RequestId) -> ResponseId {
        match id {
            RequestId::Int(i) => ResponseId::Int(i),
            RequestId::Str(str) => ResponseId::Str(str),
        }
    }
}

#[derive(Debug,Deserialize,Serialize,Clone)]
#[serde(untagged)]
pub enum RequestId {
    Int(i32),
    Str(String),
}

#[derive(Debug,Deserialize,Serialize)]
#[serde(untagged)]
pub enum MessageEnum {
    Request(RequestMessage),
    Notify(Notification),
}

#[derive(Debug,Deserialize,Serialize)]
pub struct RequestMessage {
    jsonrpc:String,
    id:RequestId,
    method: String,
    params: Value,
}

impl RequestMessage {
    pub fn getId(&self) -> RequestId {
        self.id.clone() 
    }

    pub fn getMethod(&self) -> String{
        return self.method.clone();
    }
    pub fn getParam(&self) -> Value {
        return self.params.clone();
    }
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct Notification {
    jsonrpc:String,
    method:String,
    params:Option<Value>
}

impl Notification {
    pub fn getMethod(&self) -> String {
        return self.method.clone();
    }
    pub fn isMethod(&self,name: &str) -> bool {
        return name == self.method;
    }
    pub fn getParams(&self) -> Option<Value> {
        return self.params.clone();
    }
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct TextDocumentItem {
    uri: String,
    languageId: String,
    version: i32,
    text: String
}

impl TextDocumentItem {
    pub fn text(&self) -> &String {
        return &self.text;
    }
    pub fn languageId(&self) -> &String {
        return &self.languageId;
    }
    pub fn version(&self) -> i32 {
        return self.version;
    }
    pub fn uri(&self) -> &String {
        return &self.uri;
    }
}

#[derive(Debug,Deserialize,Serialize)]
pub struct ResponseMessage {
    jsonrpc:String,
    id:ResponseId,
    result: Option<ResponseEnum>,
    error: Option<ResponseError>
}

impl ResponseMessage {
    pub fn with_response(id:ResponseId, res: ResponseEnum) -> ResponseMessage {
        let mut response:ResponseMessage = Default::default();
        response.id = id;
        response.result = Option::Some(res);
        return response;
    }
    pub fn with_error(id:ResponseId, err: ResponseError) -> ResponseMessage {
        let mut res:ResponseMessage = Default::default();
        res.id = id;
        res.error = Option::Some(err);
        return res;
    }
}

impl Default for ResponseMessage {
    fn default() -> ResponseMessage {
        ResponseMessage {
            jsonrpc: String::from("2.0"),
            id: ResponseId::Null,
            result: Option::None,
            error: Option::None,
        }
    }
}

#[derive(Debug,Deserialize,Serialize)]
#[serde(untagged)]
pub enum ResponseEnum {
    Initialize(InitializeResult),
    Completion(Vec<CompletionItem>),
}

#[derive(Debug,Deserialize,Serialize)]
pub struct InitializeResult {
    capabilities: ServerCapabilities,
    serverInfo:Option<ServerInfo>,
}

impl Default for InitializeResult {
    fn default() -> InitializeResult {
        InitializeResult {
            capabilities: Default::default(),
            serverInfo: Option::Some(Default::default())
        }
    }
}


#[derive(Debug,Deserialize,Serialize,Clone)]
#[serde(untagged)]
pub enum TextDocumentSyncEnum {
    Kind(TextDocumentSyncKind),
    Options(TextDocumentSyncOptions),
}

impl TextDocumentSyncEnum {
    pub fn kind_none() -> TextDocumentSyncEnum {
        TextDocumentSyncEnum::Kind(TextDocumentSyncKind::none())
    }
    pub fn kind_full() -> TextDocumentSyncEnum {
        TextDocumentSyncEnum::Kind(TextDocumentSyncKind::full())
    }
    pub fn kind_incremental() -> TextDocumentSyncEnum {
       TextDocumentSyncEnum::Kind(TextDocumentSyncKind::incremental())
    }
    pub fn options_none(open_close: bool) -> TextDocumentSyncEnum {
        TextDocumentSyncEnum::Options(TextDocumentSyncOptions::from(open_close,TextDocumentSyncKind::none()))
    }
    pub fn options_full(open_close: bool) -> TextDocumentSyncEnum {
        TextDocumentSyncEnum::Options(TextDocumentSyncOptions::from(open_close,TextDocumentSyncKind::full()))
    }
    pub fn options_incremental(open_close: bool) -> TextDocumentSyncEnum {
        TextDocumentSyncEnum::Options(TextDocumentSyncOptions::from(open_close,TextDocumentSyncKind::incremental()))
    }
}

#[derive(Debug,Deserialize_repr,Serialize_repr,Clone)]
#[repr(u8)]
pub enum TextDocumentSyncKind {
    None = 0,
    Full = 1,
    Incremental = 2,
}

impl TextDocumentSyncKind {
    pub fn none() -> TextDocumentSyncKind {
        TextDocumentSyncKind::None
    }
    pub fn full() -> TextDocumentSyncKind {
        TextDocumentSyncKind::Full
    }
    pub fn incremental() -> TextDocumentSyncKind {
        TextDocumentSyncKind::Incremental
    }
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct TextDocumentSyncOptions {
    openClose: Option<bool>,
    change: Option<TextDocumentSyncKind>
}

impl TextDocumentSyncOptions {
    pub fn from(open_close:bool, change: TextDocumentSyncKind) -> TextDocumentSyncOptions{
        TextDocumentSyncOptions {
            openClose: Option::Some(open_close),
            change: Option::Some(change),
        }
    }
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct ServerCapabilities {
    positionEncoding: String,
    textDocumentSync: TextDocumentSyncEnum,
    completionProvider: CompletionOptions,
}
impl Default for ServerCapabilities {
    fn default() -> ServerCapabilities {
        ServerCapabilities {
            positionEncoding: String::from("utf-8"), 
            textDocumentSync: TextDocumentSyncEnum::options_incremental(true),
            completionProvider: CompletionOptions::default(),
        }
    }
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct CompletionOptions {
    // workDoneProgress: bool,
    resolveProvider: bool,
    triggerCharacters: Vec<String>,
}

impl CompletionOptions {
    fn triggers() -> Vec<String>{
        let trigger = [".",","];
        let mut v = Vec::new();
        for t in trigger.iter() {
            v.push(String::from(*t));
        }
        return v;
    }
}

impl Default for CompletionOptions {
    fn default() -> CompletionOptions {
        CompletionOptions {
            // workDoneProgress: false,
            resolveProvider: true,
            triggerCharacters: CompletionOptions::triggers(),
        }
    }
}

#[derive(Debug,Deserialize,Serialize)]
pub struct ServerInfo {
    name:String,
    version:String,
}

impl Default for ServerInfo {
    fn default() -> ServerInfo {
        ServerInfo {
            name: String::from("test_lsp"),
            version: String::from("0.0.1"),
        }
    }
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct ResponseError {
    code: ErrorCode,
    message: String,
    data: Option<Value>
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct ClientInfo {
    name: String,
    version: Option<String>,
}

impl fmt::Display for ClientInfo{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}-{}", self.name,match &self.version {Some(v) => v.clone(), None => "null".to_string()})
    }
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct WorkspaceFolder{
    uri: String,
    name: String
}

#[derive(Debug,Deserialize,Serialize,Clone)]
#[serde(rename_all = "lowercase")]
enum TraceValue {
    Off,
    Message,
    Verbose,
}
#[derive(Debug,Deserialize,Serialize,Clone)]
#[serde(untagged)]
pub enum RequestEnum {
    Initialize(InitializeParam),
}


#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct InitializeParam {
    /**
	 * The process Id of the parent process that started the server. Is null if
	 * the process has not been started by another process. If the parent
	 * process is not alive then the server should exit (see exit notification)
	 * its process.
	 */
	processId: Option<i32>,

	/**
	 * Information about the client
	 *
	 * @since 3.15.0
	 */
	clientInfo: ClientInfo,
	/**
	 * The locale the client is currently showing the user interface
	 * in. This must not necessarily be the locale of the operating
	 * system.
	 *
	 * Uses IETF language tags as the value's syntax
	 * (See https://en.wikipedia.org/wiki/IETF_language_tag)
	 *
	 * @since 3.16.0
	 */
	locale: Option<String>,

	/**
	 * The rootPath of the workspace. Is null
	 * if no folder is open.
	 *
	 * @deprecated in favour of `rootUri`.
	 */
	rootPath: Option<String>,
	/**
	 * The rootUri of the workspace. Is null if no
	 * folder is open. If both `rootPath` and `rootUri` are set
	 * `rootUri` wins.
	 *
	 * @deprecated in favour of `workspaceFolders`
	 */
	rootUri: Option<String>,

	/**
	 * User provided initialization options.
	 */
	initializationOptions: Option<Value>,

	/**
	 * The capabilities provided by the client (editor or tool)
	 */
	capabilities: Value,

	/**
	 * The initial trace setting. If omitted trace is disabled ('off').
	 */
	trace: TraceValue,

	/**
	 * The workspace folders configured in the client when the server starts.
	 * This property is only available if the client supports workspace folders.
	 * It can be `null` if the client supports workspace folders but none are
	 * configured.
	 *
	 * @since 3.6.0
	 */
	workspaceFolders: Option<Vec<WorkspaceFolder>>,
    /*
     * Not sure why this is required, was not there in 3.17 spec of LSP
     */
    workDoneToken:String
}

impl InitializeParam {
    pub fn clientInfo(&self) -> String {
        format!("{}",self.clientInfo)
    }
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct CompletionParam {
}

#[derive(Debug,Deserialize,Serialize,Clone)]
pub struct CompletionItem {
    pub label: String,
    pub documentation: String
}


#[derive(Debug,Deserialize,Serialize,Clone)]
pub enum ErrorCode {
    ParseError = -32700,
	InvalidRequest = -32600,
	MethodNotFound = -32601,
	InvalidParams = -32602,
	InternalError = -32603,

	/**
	 * This is the start range of JSON-RPC reserved error codes.
	 * It doesn't denote a real error code. No LSP error codes should
	 * be defined between the start and end range. For backwards
	 * compatibility the `ServerNotInitialized` and the `UnknownErrorCode`
	 * are left in the range.
	 *
	 * @since 3.16.0
	 */
	jsonrpcReservedErrorRangeStart = -32099,

	/**
	 * Error code indicating that a server received a notification or
	 * request before the server received the `initialize` request.
	 */
	ServerNotInitialized = -32002,
	UnknownErrorCode = -32001,

	/**
	 * This is the end range of JSON-RPC reserved error codes.
	 * It doesn't denote a real error code.
	 *
	 * @since 3.16.0
	 */
	jsonrpcReservedErrorRangeEnd = -32000,

	/**
	 * This is the start range of LSP reserved error codes.
	 * It doesn't denote a real error code.
	 *
	 * @since 3.16.0
	 */
	lspReservedErrorRangeStart = -32899,

	/**
	 * A request failed but it was syntactically correct, e.g the
	 * method name was known and the parameters were valid. The error
	 * message should contain human readable information about why
	 * the request failed.
	 *
	 * @since 3.17.0
	 */
	RequestFailed = -32803,

	/**
	 * The server cancelled the request. This error code should
	 * only be used for requests that explicitly support being
	 * server cancellable.
	 *
	 * @since 3.17.0
	 */
	ServerCancelled = -32802,

	/**
	 * The server detected that the content of a document got
	 * modified outside normal conditions. A server should
	 * NOT send this error code if it detects a content change
	 * in its unprocessed messages. The result even computed
	 * on an older state might still be useful for the client.
	 *
	 * If a client decides that a result is not of any use anymore
	 * the client should cancel the request.
	 */
	ContentModified = -32801,

	/**
	 * The client has canceled a request and a server has detected
	 * the cancel.
	 */
	RequestCancelled = -32800,

}

