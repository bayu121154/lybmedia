use base64::{Engine, engine::general_purpose::STANDARD};
use lofty::{file::TaggedFileExt, tag::Accessor};

const MAX_COVER_BYTES: usize = 5 * 1024 * 1024;

#[derive(Debug, Default, serde::Serialize)]
pub struct Track {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub cover: Option<String>,
}

/// Files without readable tags give an empty Track.
pub fn read(path: &str) -> Track {
    let Ok(file) = lofty::read_from_path(path) else {
        return Track::default();
    };
    let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) else {
        return Track::default();
    };
    let cover = tag.pictures().first().filter(|p| p.data().len() <= MAX_COVER_BYTES).map(|p| {
        let mime = p.mime_type().map_or("image/jpeg", |m| m.as_str());
        format!("data:{mime};base64,{}", STANDARD.encode(p.data()))
    });
    Track {
        title: tag.title().map(|v| v.into_owned()),
        artist: tag.artist().map(|v| v.into_owned()),
        album: tag.album().map(|v| v.into_owned()),
        cover,
    }
}
