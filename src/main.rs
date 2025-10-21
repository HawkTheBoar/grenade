use std::{io, sync::mpsc};
use tokio::{
    fs::{File, read_dir},
    io::AsyncReadExt,
};
#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let args: Vec<String> = std::env::args().collect();
    let search = &args[1];
    let mut entries = read_dir(".").await?;
    let (tx, rx) = mpsc::channel::<String>();
    while let Ok(Some(entry)) = entries.next_entry().await {
        println!(
            "file: {:?}, file_type: {:?}",
            entry.path(),
            entry.file_type().await
        );
        let tx = tx.clone();
        tokio::spawn(async move {
            let mut file = match entry.path().leak().to_str() {
                Some(path) => File::open(path),
                None => panic!("Couldnt convert path to string"),
            }
            .await
            .unwrap();
            let mut buf = Vec::<u8>::new();
            file.read_to_end(&mut buf);
        });
    }
    Ok(())
}
