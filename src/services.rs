use tokio::process::Command;

/**
 * Represents the status of a Service.
 */
pub enum ServiceStatus {
    Running(String), // Running and in good condition
    Stopped(String), // Not running
    Error(String),   // Some error occurred
}

/**
 * The ServiceManager trait must be implemented to show the service on the
 * dashboard.
 */
pub trait ServiceManager {
    async fn status(&self) -> ServiceStatus;
    async fn start(&self) -> Result<String, String>;
    async fn stop(&self) -> Result<String, String>;
}

#[derive(Clone)]
pub struct DockerManager {
    container_name: String,
    image: String,
    arguments: Vec<String>,
}

impl ServiceManager for DockerManager {
    async fn status(&self) -> ServiceStatus {
        let mut cmd = Command::new("docker");
        cmd.args(vec![
            "container",
            "inspect",
            "-f",
            "{{.State.Status}}",
            self.container_name.as_str(),
        ]);
        // TODO: handle errors
        let output = cmd.output().await.unwrap();
        if !output.status.success() {
            let std_err = match String::from_utf8(output.stderr) {
                Ok(stderr) => stderr,
                Err(err) => format!("Could not parse STDERR: {}", err),
            };
            return ServiceStatus::Error(std_err);
        }

        match String::from_utf8(output.stdout) {
            Ok(output) => {
                if output == "running" {
                    return ServiceStatus::Running("".to_string());
                } else {
                    return ServiceStatus::Stopped("".to_string());
                }
            }
            Err(message) => {
                return ServiceStatus::Error(format!("Could not parse STDOUT: {}", message));
            }
        };
    }

    async fn start(&self) -> Result<String, String> {
        let mut cmd = Command::new("docker");
        cmd.arg("--name");
        cmd.arg(self.container_name.clone());
        cmd.args(self.arguments.clone());
        cmd.arg(self.image.clone());
        let output = match cmd.output().await {
            Ok(result) => result,
            Err(message) => {
                return Err(message.to_string());
            }
        };

        if output.status.success() {
            return Ok("Started docker container.".to_string());
        } else {
            let messages = match String::from_utf8(output.stderr) {
                Ok(stderr) => stderr,
                Err(error) => format!("Could not parse STDERR: {}", error),
            };
            return Err(format!("Failed to start docker container: {}", messages));
        }
    }

    async fn stop(&self) -> Result<String, String> {
        let mut cmd = Command::new("docker");
        cmd.arg("stop").arg(self.container_name.clone());

        let output = match cmd.output().await {
            Ok(result) => result,
            Err(message) => {
                return Err(message.to_string());
            }
        };

        if output.status.success() {
            return Ok("Stopped docker container.".to_string());
        } else {
            let messages = match String::from_utf8(output.stderr) {
                Ok(result) => result,
                Err(error) => format!("Could not parse STDERR: {}", error),
            };
            return Err(format!("Failed to stop docker container: {}", messages));
        }
    }
}
