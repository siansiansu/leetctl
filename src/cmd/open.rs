//! Open command
use crate::{Error, Result};
use clap::Args;

/// Open command arguments
#[derive(Args)]
#[command(group = clap::ArgGroup::new("question-id").args(&["id", "daily"]).required(true))]
pub struct OpenArgs {
    /// Question id
    #[arg(value_parser = clap::value_parser!(i32))]
    pub id: Option<i32>,

    /// Open today's daily challenge
    #[arg(short = 'd', long)]
    pub daily: bool,
}

impl OpenArgs {
    /// `open` handler: prints the problem's URL, then opens it in the default browser.
    pub async fn run(&self) -> Result<()> {
        use crate::Cache;

        let cache = Cache::new()?;
        let id = match self.id {
            Some(id) => id,
            None => cache.get_daily_problem_id().await?,
        };

        // Looked up in the full list rather than through `get_problem`, which refuses database and
        // shell problems — those still have a page to open.
        let problem = super::populated_problems(&cache)
            .await?
            .into_iter()
            .find(|p| p.fid == id)
            .ok_or_else(|| -> Error {
                anyhow::anyhow!(
                    "No problem #{id} in the cache. Run `leetctl data -u` if it is new."
                )
                .into()
            })?;

        let url = cache.0.conf.sys.urls.problem(&problem.slug);
        // Printed first, so the link is there to copy when no browser can be started (over SSH).
        println!("{url}");
        crate::helper::open_url(&url)
    }
}
