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
    #[arg(short = 'b', long = "binary")]
    binary: bool,
    url: String,
}

#[tokio::main]
async fn main() {
    let cli = Args::parse();
    match download(cli.url, cli.binary, cli.output_file).await {
        Ok(_) => {}
        Err(err) => {
            eprint!("{:?}", err)
        }
    }
}

async fn download(
    target: String,
    binary: bool,
    output_file: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let url = Url::parse(&target)?;
    let client = Client::builder()
        .user_agent("rget@".to_owned() + env!("CARGO_PKG_VERSION"))
        .build()?;
    let response = client.get(url).send().await?;
    let status = response.status();

    if 400 <= status.as_u16() {
        let body = response.text().await?;
        eprintln!("{}", body);
        let msg = format!("Error code: {}", status.as_u16());
        return Err(msg.into());
    }

    if let Some(path) = output_file {
        let mut file = File::create(PathBuf::from(path))?;
        if binary {
            let bytes = response.bytes().await?;
            return file.write_all(bytes.as_ref()).map_err(Into::into);
        } else {
            let body = response.text().await?;
            write!(file, "{}", body)?;
        }
    } else {
        let body = response.text().await?;
        println!("{}", body);
    }

    Ok(())
}
