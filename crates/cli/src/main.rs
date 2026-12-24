use std::path::PathBuf;

use anyhow::{Context, Result};
use app_core::{ArticleState, CheckOutcome, Reader, Storyteller, product};
use app_feeds::{Limits, WebArticles, WebFeeds};
use app_narrator::{Assistant, Locations};
use app_store::SqliteStore;
use app_voice::PiperVoice;
use chrono::Local;
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    #[arg(long, global = true)]
    data_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Add { address: String },
    Remove { site: i64 },
    Sites,
    Refresh,
    List,
    Dismiss { article: i64 },
    Listen { article: i64, output: PathBuf },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let data_dir = match cli.data_dir {
        Some(path) => path,
        None => dirs::data_dir()
            .context("pasta de dados não encontrada")?
            .join(product::SLUG),
    };
    let reader = Reader::new(
        WebFeeds::new(Limits::default())?,
        SqliteStore::open(&data_dir.join("data.db"))?,
    );

    match cli.command {
        Command::Add { address } => {
            let site = reader.add_site(&address, &Local::now()).await?;
            println!("{} {} {}", site.id, site.name, site.feed_url);
        }
        Command::Remove { site } => reader.remove_site(site)?,
        Command::Sites => {
            for site in reader.sites()? {
                let status = site
                    .last_error
                    .map_or_else(|| "ok".to_owned(), |error| error.to_string());
                println!("{} {} {} [{status}]", site.id, site.name, site.feed_url);
            }
        }
        Command::Refresh => {
            let report = reader.refresh(&Local::now()).await?;
            match report.outcome {
                CheckOutcome::Offline => println!("sem internet"),
                _ => println!("{} novidades", report.added),
            }
        }
        Command::List => {
            let articles = reader.unread()?;
            if articles.is_empty() {
                println!("tudo em dia");
            }
            for article in articles {
                let date = article.published_at.map_or_else(
                    || "sem data".to_owned(),
                    |date| date.with_timezone(&Local).format("%d/%m/%Y").to_string(),
                );
                println!(
                    "{} {} ({}, {date})",
                    article.id, article.title, article.site_name
                );
            }
        }
        Command::Dismiss { article } => reader.mark(article, ArticleState::Dismissed)?,
        Command::Listen { article, output } => {
            let directory = dirs::data_dir()
                .context("pasta de dados não encontrada")?
                .join(product::SLUG);
            let home = dirs::home_dir().context("pasta pessoal não encontrada")?;
            let locations = Locations {
                programs: Vec::new(),
                workspace: directory.join("assistant"),
                antigravity_data: home.join(".gemini/antigravity-cli"),
            };
            let settings = reader.settings()?;
            let assistant = Assistant::installed(settings.assistant, &locations);
            let storyteller = Storyteller::new(
                WebArticles::new(Limits::default())?,
                PiperVoice::new(directory.join("voice")),
            );
            let article = reader.article(article)?;
            let script = storyteller
                .script(&assistant, &article.title, &article.link)
                .await?;
            let audio = storyteller.speak(&script, settings.voice_speed).await?;
            std::fs::write(output, audio)?;
        }
    }
    Ok(())
}
