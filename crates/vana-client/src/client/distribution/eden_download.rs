//! Eden's two published mirrors serve the same full installer. The only part
//! consumed by the client is the pinned game pack, checked before extraction.
use super::*;

pub(super) const SIZE: u64 = 5_771_573_370;
const MIRRORS: [&str; 2] = [
    "https://drive.usercontent.google.com/download?id=1kLPVfruGCzXkkT2XQ-pmiSh4akHMLjo2&export=download&confirm=t",
    "https://drive.usercontent.google.com/download?id=1pmiBM3vroAAInHlUaElVLQF-FikRQm55&export=download&confirm=t",
];

fn total_after(status: u16, range: Option<&str>, length: Option<u64>, offset: u64) -> Result<u64> {
    ensure!(offset < SIZE, "Invalid download position");
    if status == 200 && offset == 0 && length.is_none_or(|n| n == SIZE) {
        return Ok(SIZE);
    }
    ensure!(status == 206, "Eden mirror did not provide the requested archive");
    let range = range.and_then(|s| s.strip_prefix("bytes ")).context("Missing download range")?;
    let (span, total) = range.split_once('/').context("Missing download size")?;
    let (from, to) = span.split_once('-').context("Invalid download range")?;
    let end: u64 = to.parse()?;
    ensure!(
        total.parse::<u64>()? == SIZE
            && from.parse::<u64>()? == offset
            && (offset..SIZE).contains(&end)
            && length.is_none_or(|n| n == end + 1 - offset),
        "Unexpected Eden download range"
    );
    Ok(end + 1)
}

fn transfer(url: &str, file: &mut fs::File, progress: &Progress) -> Result<()> {
    let mut done = file.metadata()?.len();
    let agent = horizon::agent();
    let mut buf = vec![0; 256 * 1024];
    while done < SIZE {
        progress.check()?;
        progress.report(Step::Archive, done, SIZE, "Downloading Eden535.zip".into());
        let mut response =
            agent.get(url).header("Range", format!("bytes={done}-")).header("Accept-Encoding", "identity").call()?;
        let h = response.headers();
        let kind = h.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("");
        ensure!(!kind.starts_with("text/"), "The Eden mirror returned a web page");
        let end = total_after(
            response.status().as_u16(),
            h.get("content-range").and_then(|x| x.to_str().ok()),
            h.get("content-length").and_then(|x| x.to_str().ok()?.parse().ok()),
            done,
        )?;
        let mut stream = response.body_mut().as_reader().take(end - done);
        while done < end {
            progress.check()?;
            let n = stream.read(&mut buf)?;
            ensure!(n != 0, "Interrupted Eden download");
            file.write_all(&buf[..n])?;
            done += n as u64;
            progress.report(Step::Archive, done, SIZE, "Downloading Eden535.zip".into());
        }
    }
    Ok(())
}

pub(super) fn fetch(path: &Path, progress: &Progress) -> Result<()> {
    let mut file = fs::OpenOptions::new().create(true).append(true).open(path)?;
    ensure!(file.metadata()?.len() <= SIZE, "Unexpected cached archive size");
    if transfer(MIRRORS[0], &mut file, progress).is_ok() {
        return Ok(());
    }
    progress.check()?;
    transfer(MIRRORS[1], &mut file, progress)
        .context("Eden download interrupted. Retry to resume or put Eden535.zip in Downloads")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resume_requires_the_requested_range_and_known_archive_size() {
        assert_eq!(total_after(206, Some("bytes 8-31/5771573370"), Some(24), 8).unwrap(), 32);
        assert!(total_after(200, None, Some(SIZE), 8).is_err());
        assert!(total_after(206, Some("bytes 0-31/5771573370"), Some(32), 8).is_err());
        assert!(total_after(206, Some("bytes 8-31/64"), Some(24), 8).is_err());
        assert!(total_after(200, None, Some(902), 0).is_err());
        assert_eq!(total_after(200, None, Some(SIZE), 0).unwrap(), SIZE);
    }

    #[test]
    #[ignore = "requires the two public Eden download mirrors"]
    fn eden_mirrors_supply_resumable_zip_bytes() -> Result<()> {
        for url in MIRRORS {
            let mut response =
                horizon::agent().get(url).header("Range", "bytes=0-63").header("Accept-Encoding", "identity").call()?;
            ensure!(
                total_after(
                    response.status().as_u16(),
                    response.headers().get("content-range").and_then(|v| v.to_str().ok()),
                    Some(64),
                    0
                )? == 64
            );
            let mut first = [0; 64];
            response.body_mut().as_reader().read_exact(&mut first)?;
            ensure!(first.starts_with(b"PK\x03\x04"));
        }
        Ok(())
    }
}
