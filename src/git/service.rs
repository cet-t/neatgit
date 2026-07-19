use color_eyre::eyre::Result;

use crate::git::{
    command,
    model::RepositoryState,
    parser::{parse_branch, parse_file, parse_log, parse_stash},
};

// このサービスを通じてAppはGitを操作する
pub struct GitService;

impl GitService {
    // RepositroyStateの生成
    pub fn load_repository_state() -> Result<RepositoryState> {
        let repo_state = RepositoryState {
            root_path: command::root_path()?,
            branches: parse_branch(command::branch()?),
            commits: parse_log(command::log()?),
            head: command::get_head()?,
            files: parse_file(command::status()?),
            stashes: parse_stash(command::stash_list()?),
        };
        Ok(repo_state)
    }

    // Gitで使える機能は以下に追加する
    // push
    // pull
    // fetch
    // commit
    // merge
}
