use crate::STARTUP_TIME;
use anyhow::Context as _;
use futures_lite::stream::StreamExt;
use gpui::{App, SerializedThreadTaskTimings};
use itertools::Itertools;
use jiff::ZonedDateTime;
use log::info;
use std::{fs::DirEntry, thread::ThreadId, time::Duration};
use util::ResultExt;

const MAX_HANG_TRACES: usize = 3;

pub fn init(cx: &mut App) {
    monitor_hangs(cx);
}

fn monitor_hangs(cx: &App) {
    let main_thread_id = std::thread::current().id();

    let foreground_executor = cx.foreground_executor();
    let background_executor = cx.background_executor();

    // 3 seconds hang
    let (mut tx, mut rx) = futures::channel::mpsc::channel(3);
    foreground_executor
        .spawn(async move { while (rx.next().await).is_some() {} })
        .detach();

    background_executor
        .spawn({
            let background_executor = background_executor.clone();
            async move {
                cleanup_old_hang_traces(MAX_HANG_TRACES);

                let mut hang_time = None;

                let mut hanging = false;
                loop {
                    background_executor.timer(Duration::from_secs(1)).await;
                    match tx.try_send(()) {
                        Ok(()) => {
                            hang_time = None;
                            hanging = false;
                            continue;
                        }
                        Err(e) => {
                            let is_full = e.into_send_error().is_full();
                            if is_full && !hanging {
                                hanging = true;
                                hang_time = Some(ZonedDateTime::now());
                            }

                            if is_full {
                                save_hang_trace(main_thread_id, &background_executor, hang_time.clone().unwrap());
                            }
                        }
                    }
                }
            }
        })
        .detach();
}

#[cfg(windows)]
fn mtime(entry: &DirEntry) -> u64 {
    use std::os::windows::fs::MetadataExt;
    entry.metadata().map(|m| m.last_write_time()).unwrap_or(0)
}

#[cfg(not(windows))]
fn mtime(entry: &DirEntry) -> i64 {
    use std::os::unix::fs::MetadataExt;
    entry.metadata().map(|m| m.mtime()).unwrap_or(0)
}

fn cleanup_old_hang_traces(to_keep: usize) {
    let Ok(entries) = std::fs::read_dir(paths::locations::hang_traces_dir()) else {
        return;
    };
    let files: Vec<_> = entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "miniprof"))
        .sorted_unstable_by_key(mtime)
        .collect();

    let len = files.len();
    if len > to_keep {
        for entry in files.iter().take(len.saturating_sub(to_keep)) {
            std::fs::remove_file(entry.path()).log_err();
        }
    }
}

fn save_hang_trace(main_thread_id: ThreadId, background_executor: &gpui::BackgroundExecutor, hang_time: ZonedDateTime) {
    let thread_timings = background_executor.dispatcher.get_all_timings();
    let thread_timings = thread_timings
        .into_iter()
        .map(|mut timings| {
            if timings.thread_id == main_thread_id {
                timings.thread_name = Some("main".to_string());
            }

            SerializedThreadTaskTimings::convert(*STARTUP_TIME.get().unwrap(), timings)
        })
        .collect::<Vec<_>>();

    let trace_path =
        paths::locations::hang_traces_dir().join(format!("hang-{}.miniprof", hang_time.strftime("%Y-%m-%d_%H-%M-%S")));

    let Some(timings) = serde_json::to_string(&thread_timings)
        .context("hang timings serialization")
        .log_err()
    else {
        return;
    };

    cleanup_old_hang_traces(MAX_HANG_TRACES - 1);

    std::fs::write(&trace_path, timings)
        .context("hang trace file writing")
        .log_err();

    info!("hang detected, trace file saved at: {}", trace_path.display());
}
