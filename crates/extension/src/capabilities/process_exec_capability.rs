use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ProcessExecCapability {
    /// The command to execute.
    pub command: String,
    /// The arguments to pass to the command. Use `*` for a single wildcard argument.
    /// If the last element is `**`, then any trailing arguments are allowed.
    pub args: Vec<String>,
}

impl ProcessExecCapability {
    /// Returns whether the capability allows the given command and arguments.
    pub fn allows(&self, desired_command: &str, desired_args: &[impl AsRef<str> + std::fmt::Debug]) -> bool {
        if self.command != desired_command && self.command != "*" {
            return false;
        }

        for (ix, arg) in self.args.iter().enumerate() {
            if arg == "**" {
                return true;
            }

            if ix >= desired_args.len() {
                return false;
            }

            if arg != "*" && arg != desired_args[ix].as_ref() {
                return false;
            }
        }

        self.args.len() >= desired_args.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allows_with_exact_match() {
        let capability = ProcessExecCapability {
            command: "ls".to_string(),
            args: vec!["-la".to_string()],
        };

        assert!(capability.allows("ls", &["-la"]));
        assert!(!capability.allows("ls", &["-l"]));
        assert!(!capability.allows("pwd", &[] as &[&str]));
    }

    #[test]
    fn test_allows_with_wildcard_arg() {
        let capability = ProcessExecCapability {
            command: "git".to_string(),
            args: vec!["*".to_string()],
        };

        assert!(capability.allows("git", &["status"]));
        assert!(capability.allows("git", &["commit"]));
        // Too many args.
        assert!(!capability.allows("git", &["status", "-s"]));
        // Wrong command.
        assert!(!capability.allows("npm", &["install"]));
    }

    #[test]
    fn test_allows_with_double_wildcard() {
        let capability = ProcessExecCapability {
            command: "cargo".to_string(),
            args: vec!["test".to_string(), "**".to_string()],
        };

        assert!(capability.allows("cargo", &["test"]));
        assert!(capability.allows("cargo", &["test", "--all"]));
        assert!(capability.allows("cargo", &["test", "--all", "--no-fail-fast"]));
        // Wrong first arg.
        assert!(!capability.allows("cargo", &["build"]));
    }

    #[test]
    fn test_allows_with_mixed_wildcards() {
        let capability = ProcessExecCapability {
            command: "docker".to_string(),
            args: vec!["run".to_string(), "*".to_string(), "**".to_string()],
        };

        assert!(capability.allows("docker", &["run", "nginx"]));
        assert!(!capability.allows("docker", &["run"]));
        assert!(capability.allows("docker", &["run", "ubuntu", "bash"]));
        assert!(capability.allows("docker", &["run", "alpine", "sh", "-c", "echo hello"]));
        // Wrong first arg.
        assert!(!capability.allows("docker", &["ps"]));
    }
}
