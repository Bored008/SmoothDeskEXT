//! LastWave YouTube Music engine bridge.
//! Runs `YtMusic` and `Player` on a named background tokio runtime and forwards results/events
//! back to the UI thread via `Msg::Yt`.
#![allow(dead_code)]

use crate::jobs::{self, Link, Msg};
use lastwave_core::{
    catalog::Track,
    lyrics::{Lyrics, LyricsQuery},
    paths::Paths,
    player::PlayerEvent,
};
use lastwave_ytmusic::{Player, YtMusic};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Mutex,
};
use tokio::sync::mpsc;

/// Messages sent from the background LastWave runtime to the shell UI thread.
pub enum YtMsg {
    Event(PlayerEvent),
    Search { query: String, tracks: Result<Vec<Track>, String> },
    QueueTracks { tracks: Result<Vec<Track>, String> },
    Lyrics { uri: String, lyrics: Result<Option<Lyrics>, String> },
    Cover { uri: String, pixels: Option<Pixels> },
    Error(String),
}

pub struct YtEngine {
    rt: tokio::runtime::Runtime,
    paths: Paths,
    client: YtMusic,
    player: Arc<Mutex<Option<Player>>>,
    link: Link,
    search_seq: Arc<AtomicU64>,
}

impl YtEngine {
    pub fn new(link: Link) -> Result<Self, String> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .thread_name("lastwave-yt")
            .build()
            .map_err(|e| format!("Failed to start music runtime: {e}"))?;
        let paths = Paths::resolve().map_err(|e| format!("Failed to resolve music paths: {e}"))?;
        let client = YtMusic::new(&paths).map_err(|e| format!("Failed to init YT Music: {e}"))?;
        Ok(Self {
            rt,
            paths,
            client,
            player: Arc::new(Mutex::new(None)),
            link,
            search_seq: Arc::new(AtomicU64::new(0)),
        })
    }

    pub fn deps_status() -> (bool, bool) {
        (jobs::locate_ytdlp().is_some(), jobs::locate_mpv().is_some())
    }

    pub fn search(&self, query: String) {
        let q = query.trim().to_string();
        if q.is_empty() {
            return;
        }
        let seq = self.search_seq.fetch_add(1, Ordering::SeqCst) + 1;
        let current_seq = self.search_seq.clone();
        let client = self.client.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            let res = client
                .search(&q)
                .await
                .map(|r| r.tracks)
                .map_err(|e| format!("Search failed: {e}"));
            if current_seq.load(Ordering::SeqCst) == seq {
                link.send(Msg::Yt(YtMsg::Search { query: q, tracks: res }));
            }
        });
    }

    pub fn play(&self, context_uri: String, track_uri: Option<String>) {
        let existing = self.player.lock().unwrap().clone();
        if let Some(player) = existing {
            if let Err(e) = player.play(context_uri.clone(), track_uri.clone()) {
                // Player channel died; clear it and re-spawn below.
                *self.player.lock().unwrap() = None;
                let _ = e;
            } else {
                return;
            }
        }
        let client = self.client.clone();
        let paths = self.paths.clone();
        let player_slot = self.player.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            if jobs::locate_mpv().is_none() {
                // Still let Player::spawn_with_args try in case mpv is on PATH,
                // or surface its clean error message.
            }
            let (ev_tx, mut ev_rx) = mpsc::unbounded_channel::<PlayerEvent>();
            let extra_args: Vec<String> = std::env::var("LASTWAVE_MPV_ARGS")
                .unwrap_or_default()
                .split_whitespace()
                .map(str::to_owned)
                .collect();
            match Player::spawn_with_args(client, &paths, u16::MAX, ev_tx, extra_args).await {
                Ok(player) => {
                    *player_slot.lock().unwrap() = Some(player.clone());
                    let link_ev = link.clone();
                    tokio::spawn(async move {
                        while let Some(ev) = ev_rx.recv().await {
                            link_ev.send(Msg::Yt(YtMsg::Event(ev)));
                        }
                    });
                    if let Err(e) = player.play(context_uri, track_uri) {
                        link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
                    }
                }
                Err(e) => {
                    link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
                }
            }
        });
    }

    pub fn toggle(&self, has_track: bool) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.toggle(has_track) {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn pause(&self) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            let _ = player.pause();
        }
    }

    pub fn next(&self) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.next() {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn previous(&self) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.previous() {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn seek(&self, position_ms: u32) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            let _ = player.seek(position_ms);
        }
    }

    pub fn skip_to(&self, uri: String) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.skip_to(&uri) {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn add_to_queue(&self, uri: String) {
        if let Some(player) = self.player.lock().unwrap().as_ref() {
            if let Err(e) = player.add_to_queue(&uri) {
                self.link.send(Msg::Yt(YtMsg::Error(format!("{e}"))));
            }
        }
    }

    pub fn stop(&self) {
        if let Some(player) = self.player.lock().unwrap().take() {
            player.shutdown();
        }
    }

    pub fn shutdown(&self) {
        self.stop();
    }

    pub fn fetch_queue(&self, uris: Vec<String>) {
        if uris.is_empty() {
            self.link.send(Msg::Yt(YtMsg::QueueTracks { tracks: Ok(Vec::new()) }));
            return;
        }
        let client = self.client.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            let res = client
                .tracks_by_uri(&uris)
                .await
                .map_err(|e| format!("Queue lookup failed: {e}"));
            link.send(Msg::Yt(YtMsg::QueueTracks { tracks: res }));
        });
    }

    pub fn fetch_lyrics(&self, uri: String, title: String, artist: String, album: String, duration_ms: u32) {
        let client = self.client.clone();
        let link = self.link.clone();
        self.rt.spawn(async move {
            let query = LyricsQuery {
                uri: &uri,
                title: &title,
                artist: &artist,
                album: &album,
                duration_ms,
            };
            let res = client
                .lyrics(&query)
                .await
                .map_err(|e| format!("Lyrics lookup failed: {e}"));
            link.send(Msg::Yt(YtMsg::Lyrics { uri, lyrics: res }));
        });
    }

    pub fn fetch_cover(&self, uri: String, url: String) {
        let link = self.link.clone();
        os::util::thread("yt-cover", move || {
            let pixels = os::web::fetch(&url, 2 << 20, |_| {})
                .ok()
                .and_then(|bytes| os::image::decode(&bytes, 256).ok());
            link.send(Msg::Yt(YtMsg::Cover { uri, pixels }));
        });
    }
}
