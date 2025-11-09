use std::{env::current_exe, fs, path::PathBuf, str::FromStr};

#[derive(Clone, Debug)]
pub struct Config {
    port: u32,
    ip: String,
    template_path: PathBuf,
}

impl Config {
    pub fn new() -> Self {
        let exe_path = current_exe().expect("Could not get the path to the servestat executable."); // NOTE: we want to panic if we cannot get the current executable.
        let root_dir = exe_path
            .parent()
            .expect("Could not get the path to the directory the servestat executable is in.");
        let template_dir = root_dir.join("templates");

        return Self {
            port: 3000,
            ip: String::from_str("0.0.0.0").unwrap(),
            template_path: template_dir,
        };
    }

    pub fn from_toml_file(toml_file: &PathBuf) -> Self {
        let mut config = Self::new();

        match fs::read(toml_file) {
            Ok(contents) => {
                // TODO: convert to a string and then parse the TOML.
                // let data = match String::from_utf8(contents);
            }
            Err(err) => {
                // TODO: do some logging here.
            }
        }

        return config;
    }
}
