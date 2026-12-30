//! Settings consistency between tool-side parsing and runtime publication.

mod vendor {
    pub mod tests {
        #[test]
        fn tool_and_runtime_publish_same_settings() {
            for (text, expected) in [
                ("off", larp_gpu::hdr::Mode::Off),
                ("0", larp_gpu::hdr::Mode::Off),
                ("hdr10", larp_gpu::hdr::Mode::Hdr10),
                ("1", larp_gpu::hdr::Mode::Hdr10),
                ("renodx", larp_gpu::hdr::Mode::RenoDx),
                ("2", larp_gpu::hdr::Mode::RenoDx),
            ] {
                assert_eq!(
                    larp_gpu::hdr::parse_mode(text),
                    Some(expected),
                    "tool parser and runtime setting disagree for {text}"
                );
                assert_eq!(
                    larp_gpu::hdr::parse_mode(&format!(" {text} ")),
                    Some(expected),
                    "whitespace normalization differs between tool and runtime"
                );
            }
            assert_eq!(larp_gpu::hdr::parse_mode("not-a-mode"), None);
        }
    }
}
