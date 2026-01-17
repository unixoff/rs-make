use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub version: u8,
    pub shell: String,
    pub spec: Vec<Spec>,
}

#[derive(Debug, Deserialize)]
pub struct Spec {
    pub name: String,

    #[serde(default)]
    pub help: Option<String>,

    #[serde(default)]
    pub cmd: Option<Cmd>,

    #[serde(default)]
    pub option: Vec<OptionFlag>,

    #[serde(default)]
    pub spec: Vec<Spec>,

    #[serde(default, rename = "async")]
    pub r#async: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct OptionFlag {
    pub name: String,
    pub short: String,
    pub cmd: String,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Cmd {
    Single(String),
    List(Vec<String>),
    Complex(Vec<CmdItem>),
}

#[derive(Debug, Deserialize)]
pub struct CmdItem {
    pub cmd: String,

    #[serde(default)]
    pub option: Vec<OptionFlag>,
}
