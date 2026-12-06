// Skin detalhada, montada pelo build.rs a partir do pacote de gatos.

pub struct PackCoat {
    pub id: &'static str,
    pub pal: &'static [u32],
    /// Nome, largura, altura, linhas abaixo do chão e os pixels.
    pub frames: &'static [(&'static str, i32, i32, i32, &'static [(i8, i8, u8)])],
}

include!(concat!(env!("OUT_DIR"), "/pacote.rs"));

/// A skin detalhada existe neste exe (o pacote estava presente no build).
pub fn available() -> bool {
    !COATS.is_empty()
}

pub fn coat(id: &str) -> Option<&'static PackCoat> {
    COATS.iter().find(|c| c.id == id)
}

pub fn emote(
    name: &str,
) -> Option<&'static (
    &'static str,
    &'static [u32],
    i32,
    i32,
    &'static [(i8, i8, u8)],
)> {
    EMOTES.iter().find(|e| e.0 == name)
}
