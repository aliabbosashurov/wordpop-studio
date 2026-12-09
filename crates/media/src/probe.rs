//! Media inspection with FFprobe.

use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::{MediaError, Result, tail};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MediaInfo {
    pub duration_ms: Option<u32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// Average video frame rate as `(num, den)`.
    pub frame_rate: Option<(u32, u32)>,
    pub frame_count: Option<u32>,
    pub video_codec: Option<String>,
    pub pixel_format: Option<String>,
    pub audio_codec: Option<String>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u32>,
    /// Audio stream duration (may differ slightly from the container).
    pub audio_duration_ms: Option<u32>,
}

fn secs_to_ms(v: Option<&Value>) -> Option<u32> {
    let secs: f64 = v?.as_str()?.parse().ok()?;
    (secs.is_finite() && secs >= 0.0).then(|| (secs * 1000.0).round() as u32)
}

fn parse_rate(s: &str) -> Option<(u32, u32)> {
    let (n, d) = s.split_once('/')?;
    let (n, d) = (n.parse().ok()?, d.parse().ok()?);
    (d != 0 && n != 0).then_some((n, d))
}

/// Parses `ffprobe -print_format json -show_format -show_streams` output.
pub fn parse_probe_json(json: &str) -> Result<MediaInfo> {
    let doc: Value = serde_json::from_str(json).map_err(|e| MediaError::Parse { what: "ffprobe output".into(), message: e.to_string() })?;
    let mut info = MediaInfo { duration_ms: secs_to_ms(doc.pointer("/format/duration")), ..MediaInfo::default() };
    let as_u32 = |v: Option<&Value>| v.and_then(|x| x.as_u64().or_else(|| x.as_str()?.parse().ok())).and_then(|x| u32::try_from(x).ok());
    for stream in doc.get("streams").and_then(Value::as_array).into_iter().flatten() {
        match stream.get("codec_type").and_then(Value::as_str) {
            Some("video") if info.video_codec.is_none() => {
                info.video_codec = stream.get("codec_name").and_then(Value::as_str).map(str::to_owned);
                info.pixel_format = stream.get("pix_fmt").and_then(Value::as_str).map(str::to_owned);
                info.width = as_u32(stream.get("width"));
                info.height = as_u32(stream.get("height"));
                info.frame_rate = stream.get("avg_frame_rate").and_then(Value::as_str).and_then(parse_rate);
                info.frame_count = as_u32(stream.get("nb_frames"));
            }
            Some("audio") if info.audio_codec.is_none() => {
                info.audio_codec = stream.get("codec_name").and_then(Value::as_str).map(str::to_owned);
                info.sample_rate = as_u32(stream.get("sample_rate"));
                info.channels = as_u32(stream.get("channels"));
                info.audio_duration_ms = secs_to_ms(stream.get("duration"));
            }
            _ => {}
        }
    }
    Ok(info)
}

/// Inspects `path` with FFprobe.
pub fn probe(ffprobe: &Path, path: &Path) -> Result<MediaInfo> {
    let out = Command::new(ffprobe)
        .args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams"])
        .arg(path)
        .output()
        .map_err(|source| MediaError::Spawn { program: "ffprobe".into(), source })?;
    if !out.status.success() {
        return Err(MediaError::Failed { program: "ffprobe".into(), message: tail(&String::from_utf8_lossy(&out.stderr), 5) });
    }
    parse_probe_json(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_probe_output() {
        let json = r#"{"streams":[
            {"codec_type":"video","codec_name":"h264","width":1080,"height":1920,"avg_frame_rate":"30/1","nb_frames":"90","pix_fmt":"yuv420p"},
            {"codec_type":"audio","codec_name":"aac","sample_rate":"48000","channels":2,"duration":"3.000000"}],
            "format":{"duration":"3.008000"}}"#;
        let info = parse_probe_json(json).unwrap();
        assert_eq!((info.width, info.height, info.frame_rate), (Some(1080), Some(1920), Some((30, 1))));
        assert_eq!(info.duration_ms, Some(3008));
        assert_eq!(info.frame_count, Some(90));
        assert_eq!(info.channels, Some(2));
        assert_eq!(info.audio_duration_ms, Some(3000));
    }
}
