use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;
use tokio::task;
use xcap::Monitor;

fn downloads_dir() -> PathBuf {
    if let Ok(userprofile) = env::var("USERPROFILE") {
        PathBuf::from(userprofile).join("Downloads")
    } else {
        PathBuf::from("Downloads")
    }
}

#[tokio::main]
async fn main() {
    let monitor = Monitor::from_point(100, 100).unwrap();

    let (video_recorder, sx) = monitor.video_recorder().unwrap();

    let downloads = downloads_dir();
    if let Err(err) = fs::create_dir_all(&downloads) {
        eprintln!("failed to create downloads dir: {err}");
        return;
    }

    let frame_index = Arc::new(AtomicUsize::new(0));
    let downloads_for_task = downloads.clone();
    let frame_index_for_task = frame_index.clone();

    tokio::spawn(async move {
        loop {
            match sx.recv() {
                Ok(frame) => {
                    let mut raw = frame.raw;
                    let width = frame.width as u32;
                    let height = frame.height as u32;
                    let index = frame_index_for_task.fetch_add(1, Ordering::Relaxed);
                    let path = downloads_for_task.join(format!("frame_{index:06}.png"));

                    task::spawn_blocking(move || {
                        for pixel in raw.chunks_exact_mut(4) {
                            pixel.swap(0, 2); // BGRA -> RGBA
                        }

                        let image =
                            image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(width, height, raw);
                        let Some(image) = image else {
                            eprintln!("invalid frame buffer size");
                            return;
                        };

                        if let Err(err) = image.save(&path) {
                            eprintln!("failed to save frame {index}: {err}");
                        }
                    });
                }
                _ => continue,
            }
        }
    });

    println!("start");
    video_recorder.start().unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    println!("stop");
    video_recorder.stop().unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    println!("start");
    video_recorder.start().unwrap();
    tokio::time::sleep(Duration::from_secs(2)).await;
    println!("stop");
    video_recorder.stop().unwrap();
}
