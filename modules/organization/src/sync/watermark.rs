//! Where the next pull starts. WHY a lookback: `updatedAt` is the app's clock when it built the
//! statement, not commit time, so a slow transaction can commit a row whose `updatedAt` is
//! already behind the watermark. Re-reading a window behind it catches that row; upserts make
//! the overlap harmless (ADR-001: max(5 min, 2x previous batch time)).

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Watermark {
    pub updated_ms: i64,
    pub id: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeTable {
    Organization,
    Member,
}

impl ChangeTable {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Organization => "organization",
            Self::Member => "member",
        }
    }
}

pub const MIN_LOOKBACK_MS: i64 = 5 * 60 * 1000;

/// The cursor to read from: the stored watermark moved back by the lookback, id reset to 0 so
/// every row of that window is read again.
pub fn start_from(stored: Option<Watermark>, prev_batch_ms: i64) -> Watermark {
    match stored {
        None => Watermark::default(),
        Some(wm) => {
            let lookback = MIN_LOOKBACK_MS.max(prev_batch_ms.saturating_mul(2));
            Watermark {
                updated_ms: (wm.updated_ms - lookback).max(0),
                id: 0,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_pull_reads_everything() {
        assert_eq!(
            start_from(None, 0),
            Watermark {
                updated_ms: 0,
                id: 0
            }
        );
    }

    #[test]
    fn lookback_is_five_minutes_or_twice_the_last_batch() {
        let wm = Some(Watermark {
            updated_ms: 1_000_000_000,
            id: 42,
        });
        assert_eq!(
            start_from(wm, 1_000).updated_ms,
            1_000_000_000 - MIN_LOOKBACK_MS
        );
        assert_eq!(start_from(wm, 400_000).updated_ms, 1_000_000_000 - 800_000);
        assert_eq!(start_from(wm, 1_000).id, 0);
        assert_eq!(
            start_from(
                Some(Watermark {
                    updated_ms: 10,
                    id: 1
                }),
                0
            )
            .updated_ms,
            0
        );
    }
}
