use clap::Parser;
use reqwest::Client;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use url::Url;

#[derive(Parser, Debug)]
#[command(about = "A small CLI tool like wget")]
struct Args {
    #[arg(short = 'o', long = "output-file")]
    output_file: Option<String>,
    url: String,
}

#[tokio::main]
async fn main() {
    let cli = Args::parse();
    match download(cli.url, cli.output_file).await {
        Ok(_) => {}
        Err(err) => {
            eprint!("{:?}", err)
        }
    }
}

async fn download(
    target: String,
    output_file: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let url = Url::parse(&target)?;
    let client = Client::new();
    let response = client.get(url).send().await;
    if response.is_ok() {
        let body = response.unwrap().text().await;
        if output_file.is_none() {
            println!("{:?}\n", body);
        } else {
            let mut file = File::create(PathBuf::from(output_file.unwrap()))?;
            return write!(file, "{:?}", body).map_err(Into::into);
        }
    }
    Ok(())
}
