static CANCEL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn cancel() {
    CANCEL.store(true, std::sync::atomic::Ordering::Release)
}
pub fn reset() {
    CANCEL.store(false, std::sync::atomic::Ordering::Release)
}
use std::{fs::File, path::Path, time::Duration};
use symphonia::core::{
    audio::SampleBuffer, codecs::DecoderOptions, io::MediaSourceStream, probe::Hint,
};
fn decode(path: &Path) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|_| "Cannot open the audio file.")?;
    if file.metadata().map_err(|_| "Cannot read file.")?.len() > 12 * 1024 * 1024 {
        return Err("Import up to 12 MB.".into());
    }
    let src = MediaSourceStream::new(Box::new(file), Default::default());
    let mut reader = symphonia::default::get_probe()
        .format(&Hint::new(), src, &Default::default(), &Default::default())
        .map_err(|_| "Unsupported audio file.")?
        .format;
    let track = reader.default_track().ok_or("Missing audio track.")?;
    let id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|_| "Unsupported audio format.")?;
    let mut data = Vec::new();
    let mut buf = Vec::new();
    loop {
        let pkt = match reader.next_packet() {
            Ok(p) => p,
            Err(symphonia::core::errors::Error::IoError(e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break
            }
            _ => return Err("Invalid audio file.".into()),
        };
        if pkt.track_id() != id {
            continue;
        }
        let samples = decoder.decode(&pkt).map_err(|_| "Audio decoding failed.")?;
        let spec = *samples.spec();
        let block = spec.rate as usize / 50;
        if block == 0 {
            return Err("Invalid sample rate.".into());
        }
        let mut tmp = SampleBuffer::<f32>::new(samples.capacity() as u64, spec);
        tmp.copy_interleaved_ref(samples);
        for frame in tmp.samples().chunks_exact(spec.channels.count()) {
            buf.push(frame.iter().sum::<f32>() / frame.len() as f32);
            if buf.len() == block {
                for x in crate::mono16(&buf) {
                    data.extend_from_slice(&((x * 32767.) as i16).to_le_bytes())
                }
                buf.clear();
                if data.len() > 960000 {
                    return Err("Import up to 30 seconds.".into());
                }
            }
        }
    }
    if data.is_empty() {
        return Err("No audio found.".into());
    }
    Ok(data)
}
pub fn clip(path: &Path, lang: String) -> Result<(String, f64), String> {
    let data = decode(path)?;
    crate::ui::emit(crate::ui::Event::Imported(data.len() as f64 / 32000.));
    #[cfg(test)]
    if crate::fixtures::active() {
        std::thread::sleep(Duration::from_millis(450));
        return Ok(("Imported test clip.".into(), data.len() as f64 / 32000.));
    }
    let (tx, mut task) = crate::begin(lang)?;
    for chunk in data.chunks(3200) {
        if CANCEL.load(std::sync::atomic::Ordering::Acquire) {
            return Err("Cancelled".into());
        }
        if tx
            .try_send(crate::cloud::Packet::Audio(chunk.to_vec()))
            .is_err()
        {
            if task.0.is_finished() {
                return task.finish().map(|s| (s, 0.));
            }
            return Err("Network too slow to import audio.".into());
        }
        std::thread::sleep(Duration::from_millis(100))
    }
    tx.try_send(crate::cloud::Packet::End)
        .map_err(|_| "Audio upload interrupted.")?;
    Ok((task.finish()?, data.len() as f64 / 32000.))
}
#[cfg(test)]
#[test]
fn fixture() {
    if let Some(p) = std::env::var_os("SVARA_WAV") {
        let data = decode(Path::new(&p)).unwrap();
        assert!(!data.is_empty() && data.len() <= 960000);
    }
}
