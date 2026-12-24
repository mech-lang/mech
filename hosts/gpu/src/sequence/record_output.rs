//! Overlap an opt-in stream's pure transformation with publication of the
//! preceding record. Only separate regular files admit this read-ahead.
#[cfg(unix)]
pub(super) fn independent_files() -> bool {
    use std::os::{fd::AsFd, unix::fs::MetadataExt};
    fn metadata(file: impl AsFd) -> std::io::Result<std::fs::Metadata> {
        std::fs::File::from(file.as_fd().try_clone_to_owned()?).metadata()
    }
    let (Ok(input), Ok(output)) = (metadata(std::io::stdin()), metadata(std::io::stdout())) else {
        return false;
    };
    input.is_file()
        && output.is_file()
        && (input.dev(), input.ino()) != (output.dev(), output.ino())
}

#[cfg(not(unix))]
pub(super) fn independent_files() -> bool {
    false
}

/// The rendezvous has no backlog. There can be one item in the writer and
/// one in the producer. Joining even on failure keeps the code backing any
/// lazily formatted views alive and gives earlier output failures priority.
pub(super) fn ordered<T: Send>(
    produce: impl FnOnce(&mut dyn FnMut(T) -> Result<(), String>) -> Result<(), String>,
    mut write: impl FnMut(T) -> Result<(), String> + Send,
) -> Result<(), String> {
    std::thread::scope(|scope| {
        let (tx, rx) = std::sync::mpsc::sync_channel(0);
        let writer = std::thread::Builder::new()
            .name("mech-record-output".into())
            .spawn_scoped(scope, move || {
                for item in rx {
                    write(item)?;
                }
                Ok::<_, String>(())
            })
            .map_err(|e| e.to_string())?;
        let result = produce(&mut |item| {
            tx.send(item)
                .map_err(|_| "record writer stopped".to_owned())
        });
        drop(tx);
        writer
            .join()
            .map_err(|_| "record writer panicked".to_owned())??;
        result
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flushes_ordered_prefix_before_returning_a_producer_error() {
        let mut received = Vec::new();
        let result = ordered(
            |send| {
                for i in 0..30 {
                    send(i)?;
                }
                Err("input".into())
            },
            |i| {
                received.push(i);
                Ok(())
            },
        );
        assert_eq!(received, (0..30).collect::<Vec<_>>());
        assert_eq!(result.unwrap_err(), "input");
    }

    #[test]
    fn an_earlier_writer_failure_wins_and_releases_the_producer() {
        let mut received = Vec::new();
        let result = ordered(
            |send| {
                for i in 0..30 {
                    send(i)?;
                }
                Ok(())
            },
            |i| {
                if i == 2 {
                    return Err("output".into());
                }
                received.push(i);
                Ok(())
            },
        );
        assert_eq!(received, [0, 1]);
        assert_eq!(result.unwrap_err(), "output");
        let result = ordered(
            |send| {
                send(1)?;
                Err("later".into())
            },
            |_| Err("earlier".into()),
        );
        assert_eq!(result.unwrap_err(), "earlier");
    }

    #[test]
    fn drains_the_final_item_and_accepts_empty_streams() {
        for count in [0, 1, 8] {
            let mut received = Vec::new();
            ordered(
                |send| (0..count).try_for_each(send),
                |i| {
                    received.push(i);
                    Ok(())
                },
            )
            .unwrap();
            assert_eq!(received, (0..count).collect::<Vec<_>>());
        }
    }
}
