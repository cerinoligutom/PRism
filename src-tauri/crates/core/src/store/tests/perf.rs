use std::time::{Duration, Instant};

use tempfile::tempdir;

use super::*;
use crate::model::Bodies;

fn scenario() -> Vec<Fetched> {
    (0..500)
        .map(|index| {
            let mut pr = crate::testing::pull_request(&format!("PR_{index}"), "ada");
            pr.number = index + 1;
            pr.url = format!("https://github.com/acme/web/pull/{}", index + 1);
            pr.title = format!("Pull request {index}");
            pr.threads = (0..20)
                .map(|thread_index| {
                    let id = format!("T_{index}_{thread_index}");
                    crate::testing::thread(
                        &id,
                        vec![
                            crate::testing::comment(
                                &format!("C_{index}_{thread_index}_1"),
                                "ada",
                                1000 + thread_index,
                            ),
                            crate::testing::comment(
                                &format!("C_{index}_{thread_index}_2"),
                                "grace",
                                2000 + thread_index,
                            ),
                        ],
                    )
                })
                .collect();
            let bodies = Bodies {
                description: format!("<p>Description for pull request {index}</p>"),
                comments: (0..20)
                    .map(|comment_index| {
                        (
                            format!("C_{index}_{comment_index}_1"),
                            format!("<p>Comment body for pull request {index}</p>"),
                        )
                    })
                    .collect(),
                hunks: (0..20)
                    .map(|thread_index| {
                        (
                            format!("T_{index}_{thread_index}"),
                            "@@ -1,3 +1,3 @@\n line\n-old\n+new\n".repeat(8),
                        )
                    })
                    .collect(),
            };
            Fetched {
                pull_request: pr,
                bodies,
            }
        })
        .collect()
}

#[test]
#[ignore = "measures a release build; run with --release --ignored --nocapture"]
fn five_hundred_pull_requests_with_twenty_threads_save_and_read_fast() {
    let dir = tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let ada = account(&store, "ada");
    let items = scenario();

    let start = Instant::now();
    store.save_fetched(ada.id, &items, 100).unwrap();
    let saving = start.elapsed();

    let start = Instant::now();
    let known = store.known(ada.id).unwrap();
    let reading_known = start.elapsed();
    assert_eq!(known.len(), 500);

    let start = Instant::now();
    let open = store.open_pull_requests().unwrap();
    let reading_open = start.elapsed();
    assert_eq!(open.len(), 500);

    let start = Instant::now();
    for item in &items {
        let k = key(ada.id, &item.pull_request.id);
        let (stored, bodies) = store.pull_request(&k).unwrap().unwrap();
        assert_eq!(stored.pull_request.threads.len(), 20);
        assert_eq!(bodies.hunks.len(), 20);
    }
    let reading_detail = start.elapsed();

    println!(
        "500 pull requests x 20 threads: save {:.1} ms, known {:.1} ms, open {:.1} ms, detail all {:.1} ms",
        saving.as_secs_f64() * 1000.0,
        reading_known.as_secs_f64() * 1000.0,
        reading_open.as_secs_f64() * 1000.0,
        reading_detail.as_secs_f64() * 1000.0,
    );
    let limit = Duration::from_secs(1);
    assert!(saving < limit, "saving took {saving:?}");
    assert!(reading_known < limit, "known took {reading_known:?}");
    assert!(reading_open < limit, "open took {reading_open:?}");
    assert!(reading_detail < limit, "detail took {reading_detail:?}");
}
