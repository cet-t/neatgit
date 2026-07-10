use color_eyre::eyre::Result;

#[derive(Debug)]
pub struct Commit {
    pub hash: String,
    pub parents: Vec<String>,
    pub author: String,
    pub time: String,
    pub message: String,
}

// このサービスを通じてAppはGitを操作する
#[derive(Debug)]
pub struct GitService {
    pub commits: Vec<Commit>,
}

impl GitService {
    // 初期化してgitコミットログをオブジェクト化する
    pub fn init() -> Result<Self> {
        let output = super::parser::exec_log()?;
        let commits = parse_log(output);
        let service = GitService { commits };
        Ok(service)
    }
}

fn parse_log(output: String) -> Vec<Commit> {
    let mut commits = Vec::new();
    for line in output.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() < 5 {
            continue;
        }
        let hash = parts[0].to_string();
        let parents = parts[1]
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();
        let author = parts[2].to_string();
        let time = parts[3].to_string();
        let message = parts[4..].join("|");

        commits.push(Commit {
            hash,
            parents,
            author,
            time,
            message,
        });
    }
    commits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_log() {
        let output = "\
2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a|1f893e43b2f8a846c98c19959e8f192b67f1a8e8 1a23b5c6d7e8f90a1b2c3d4e5f6a7b8c9d0e1f2a|Kuro|Fri Jul 10 13:00:00 2026 +0900|Initial commit
1f893e43b2f8a846c98c19959e8f192b67f1a8e8||Kuro|Fri Jul 10 12:50:00 2026 +0900|First commit | test version\
".to_string();
        let commits = parse_log(output);
        assert_eq!(commits.len(), 2);

        assert_eq!(commits[0].hash, "2fca452bd97b4c2b9a7c36a6f6df602a647d6a4a");
        assert_eq!(
            commits[0].parents,
            vec![
                "1f893e43b2f8a846c98c19959e8f192b67f1a8e8".to_string(),
                "1a23b5c6d7e8f90a1b2c3d4e5f6a7b8c9d0e1f2a".to_string()
            ]
        );
        assert_eq!(commits[0].author, "Kuro");
        assert_eq!(commits[0].time, "Fri Jul 10 13:00:00 2026 +0900");
        assert_eq!(commits[0].message, "Initial commit");

        assert_eq!(commits[1].hash, "1f893e43b2f8a846c98c19959e8f192b67f1a8e8");
        assert!(commits[1].parents.is_empty());
        assert_eq!(commits[1].author, "Kuro");
        assert_eq!(commits[1].time, "Fri Jul 10 12:50:00 2026 +0900");
        assert_eq!(commits[1].message, "First commit | test version");
    }
}
