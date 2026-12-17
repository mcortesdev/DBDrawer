//! Glifos de lucide-static 0.468.0, según font/lucide.css.
use super::*;

#[derive(Clone, Copy)]
#[repr(u32)]
pub enum Icon {
    Keyboard = 0xe283,
    Monitor = 0xe120,
    Image = 0xe0f9,
    Json = 0xe36e,
    Pdf = 0xe31a,
    Eye = 0xe0be,
    Key = 0xe4a7,
    Link = 0xe107,
    Layers = 0xe52d,
    Grip = 0xe0ee,
    Zap = 0xe1b3,
    Function = 0xe22c,
    Braces = 0xe36d,
    Copy = 0xe0a2,
    ArrowLeft = 0xe04c,
    ChevronRight = 0xe073,
    Check = 0xe070,
    Refresh = 0xe148,
    Plus = 0xe140,
    Minus = 0xe11f,
    FolderOpen = 0xe246,
    FileText = 0xe0d0,
    Save = 0xe150,
    Table2 = 0xe2f8,
    Workflow = 0xe429,
    CodeXml = 0xe205,
    Download = 0xe0b6,
    CircleHelp = 0xe082,
    Settings2 = 0xe244,
    X = 0xe1b1,
    PanelLeft = 0xe12d,
    MousePointer2 = 0xe1c2,
    Hand = 0xe1d6,
    Group = 0xe468,
    Network = 0xe128,
    Maximize = 0xe115,
    Undo2 = 0xe2a0,
    Redo2 = 0xe29f,
    ChevronDown = 0xe071,
    ArrowUp = 0xe04e,
    ArrowDown = 0xe046,
    Trash2 = 0xe18d,
    Ellipsis = 0xe0ba,
    Database = 0xe0b1,
    TriangleAlert = 0xe192,
    Pencil = 0xe1f8,
    Grid2x2Plus = 0xe62c,
    Search = 0xe154,
}
impl Icon {
    pub const BYTES: &'static [u8] = include_bytes!("../assets/fonts/lucide.ttf");
    pub fn font(size: f32) -> FontId {
        FontId::new(size, FontFamily::Name("Lucide".into()))
    }
    pub fn glyph(self) -> char {
        char::from_u32(self as u32).unwrap()
    }
    pub fn paint(self, ui: &Ui, at: Pos2, size: f32, color: Color32) {
        ui.painter().text(
            at,
            Align2::CENTER_CENTER,
            self.glyph(),
            Self::font(size),
            color,
        );
    }
    pub fn text(self, size: f32) -> RichText {
        RichText::new(self.glyph().to_string()).font(Self::font(size))
    }
}
