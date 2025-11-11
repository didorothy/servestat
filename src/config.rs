use std::{env::current_exe, fs, path::PathBuf, str::FromStr};

#[derive(Clone, Debug)]
pub struct Config {
    port: u32,
    ip: String,
    template_path: PathBuf,
}

impl Config {
    /// Creates a new instance of the Config with default values.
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

    /// Creates a new Config instance using data from a toml file.
    pub fn from_toml_file(toml_file: &PathBuf) -> Result<Self, String> {
        let mut config = Self::new();

        let contents = match fs::read_to_string(toml_file) {
            Ok(c) => c,
            Err(message) => return Err(format!("Could not read TOML file: {}", message)),
        };

        let toml_data = match contents.parse::<toml::Table>() {
            Ok(data) => data,
            Err(message) => return Err(format!("Could not parse TOML file: {}", message)),
        };

        if toml_data.contains_key("port") {
            match toml_data["port"].as_integer() {
                Some(x) => {
                    if x < u32::MAX as i64 {
                        config.port = u32::try_from(x).unwrap();
                    }
                }
                None => (),
            }
        }

        if toml_data.contains_key("ip") {
            match toml_data["ip"].as_str() {
                Some(x) => config.ip = String::from_str(x).unwrap(),
                None => (),
            }
        }

        if toml_data.contains_key("template_path") {
            match toml_data["template_path"].as_str() {
                Some(x) => config.template_path = PathBuf::from_str(x).unwrap(),
                None => (),
            }
        }

        return Ok(config);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;

    #[test]
    fn create_config_with_defaults() {
        let config = Config::new();
        assert_eq!(config.port, 3000);
        assert_eq!(config.ip, "0.0.0.0");
        //assert_eq!(config.template_path., )
    }

    #[test]
    fn create_config_from_toml_file() {
        // Because RUST is stupid and will not let me put this in global scope
        // as a constant. I guess there is a good reason for it but cannot find
        // useful way to convert to a const or static value. Seems like Rust
        // should provide idiomatic way of dealing with such a common thing.
        let good_toml_config = String::from_str(
            r#"
port = 1234
ip = "127.0.0.1"
template_path = 'C:\Users\public\servestat\templates'
"#,
        )
        .unwrap();

        let tmp_path = temp_dir().join("cfg_test.toml");
        fs::write(&tmp_path, &good_toml_config).expect("Unable to write to test config.toml file.");

        let config = Config::from_toml_file(&tmp_path).expect("Could not parse example toml file.");
        assert_eq!(config.port, 1234);
        assert_eq!(config.ip, "127.0.0.1");
        assert_eq!(
            config.template_path,
            PathBuf::from_str(r"C:\Users\public\servestat\templates").unwrap()
        )
    }
}
