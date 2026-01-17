use crate::config::Config;
use std::{fs, path::Path};

pub fn yaml_adapter(path: &Path) -> Config {
    let read_conf: Vec<u8> = fs::read(path).expect("fail read file");
    let conf_str = str::from_utf8(&read_conf).unwrap();
    let config: Config = serde_yaml::from_str(conf_str).expect("failed to parse file");

    config
}
