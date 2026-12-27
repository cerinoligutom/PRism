//! The pictures in the icon's menu. `pnpm artwork` draws them.

macro_rules! icons {
    ($($icon:ident: $name:literal, $small:literal;)+) => {
        /// The pictures in `icons/tray`, named after the files without `.png`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Icon {
            $($icon,)+
        }

        impl Icon {
            #[cfg(any(test, target_os = "macos"))]
            pub const ALL: &[Self] = &[$(Self::$icon),+];

            #[cfg(test)]
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$icon => $name,)+
                }
            }

            /// 36 by 36 pixels, for the systems that scale it.
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            pub fn png(self) -> &'static [u8] {
                match self {
                    $(Self::$icon => include_bytes!(concat!("../../icons/tray/", $name, ".png")),)+
                }
            }

            /// 16 by 16 pixels, because Windows shows it as it is.
            #[cfg(target_os = "windows")]
            pub fn image(self) -> tauri::image::Image<'static> {
                match self {
                    $(Self::$icon => tauri::include_image!($small),)+
                }
            }
        }
    };
}

icons! {
    AtSign: "at-sign", "icons/tray/small/at-sign.png";
    Reply: "reply", "icons/tray/small/reply.png";
    MessageSquare: "message-square", "icons/tray/small/message-square.png";
    Eye: "eye", "icons/tray/small/eye.png";
    Pencil: "pencil", "icons/tray/small/pencil.png";
    Users: "users", "icons/tray/small/users.png";
    Hand: "hand", "icons/tray/small/hand.png";
    CircleX: "circle-x", "icons/tray/small/circle-x.png";
    TriangleAlert: "triangle-alert", "icons/tray/small/triangle-alert.png";
    ArrowDownToLine: "arrow-down-to-line", "icons/tray/small/arrow-down-to-line.png";
    Lock: "lock", "icons/tray/small/lock.png";
    CircleCheck: "circle-check", "icons/tray/small/circle-check.png";
    MessageSquareReply: "message-square-reply", "icons/tray/small/message-square-reply.png";
    Offline: "offline", "icons/tray/small/offline.png";
    Outage: "outage", "icons/tray/small/outage.png";
    RateLimited: "rate-limited", "icons/tray/small/rate-limited.png";
    SignedOut: "signed-out", "icons/tray/small/signed-out.png";
    Keychain: "keychain", "icons/tray/small/keychain.png";
    Unexpected: "unexpected", "icons/tray/small/unexpected.png";
}

#[cfg(test)]
mod tests {
    use super::Icon;

    fn pixels(path: &str) -> (u32, u32) {
        let bytes = std::fs::read(path).unwrap_or_else(|err| panic!("{path}: {err}"));
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "{path}");
        assert_eq!(&bytes[12..16], b"IHDR", "{path}");
        let width = u32::from_be_bytes(bytes[16..20].try_into().expect("width"));
        let height = u32::from_be_bytes(bytes[20..24].try_into().expect("height"));
        (width, height)
    }

    #[test]
    fn every_icon_has_its_large_and_small_picture() {
        let directory = format!("{}/icons/tray", env!("CARGO_MANIFEST_DIR"));
        for icon in Icon::ALL {
            let name = icon.name();
            assert_eq!(
                pixels(&format!("{directory}/{name}.png")),
                (36, 36),
                "{name}"
            );
            assert_eq!(
                pixels(&format!("{directory}/small/{name}.png")),
                (16, 16),
                "{name}"
            );
        }
    }
}
