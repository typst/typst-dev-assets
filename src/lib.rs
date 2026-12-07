//! Assets for the testing & docs generation of the Typst compiler.
//!
//! These are not part of the main compiler crate to keep its size down.

macro_rules! files {
    ($($path:literal),* $(,)?) => {
        static FILES: &[(&str, &[u8])] = &[
            $((
                $path,
                include_bytes!(concat!("../files/", $path)).as_slice(),
            )),*
        ];
    }
}

/// Get a file by path.
pub fn get(path: &str) -> Option<&'static [u8]> {
    let slot;
    let mut path = path;
    if path.contains('\\') {
        slot = path.replace('\\', "/");
        path = &slot;
    }

    FILES.iter().find(|&&(p, _)| p == path).map(|&(_, d)| d)
}

/// Get a file by name, without specifying the directory.
pub fn get_by_name(filename: &str) -> Option<&'static [u8]> {
    FILES
        .iter()
        .find(|&&(p, _)| p.split('/').next_back() == Some(filename))
        .map(|&(_, d)| d)
}

/// Get all font data.
///
/// This does not include the fonts that are already part of `typst-assets`.
pub fn fonts() -> impl Iterator<Item = &'static [u8]> {
    FILES
        .iter()
        .filter(|&(p, _)| p.starts_with("fonts"))
        .map(|&(_, d)| d)
}

files! {
    "bib/bad.bib",
    "bib/scifi-authors.yaml",
    "bib/works.bib",
    "bib/works_too.bib",
    "data/bad.cbor",
    "data/bad.csv",
    "data/bad.json",
    "data/bad.toml",
    "data/bad.xml",
    "data/bad.yaml",
    "data/big-number.json",
    "data/details.toml",
    "data/example.csv",
    "data/example.xml",
    "data/hello.xml",
    "data/monday.json",
    "data/moore.csv",
    "data/toml-types.toml",
    "data/tuesday.json",
    "data/yaml-types.yaml",
    "data/zoo.csv",
    "data/zoo.json",
    "fonts/ArefRuqaaInk-Regular.subset.ttf",
    "fonts/Asana-Math.otf",
    "fonts/Cantarell-VF.otf",
    "fonts/CascadiaCode-Regular.ttf",
    "fonts/CascadiaMono-Bold.ttf",
    "fonts/CascadiaMono-Regular.ttf",
    "fonts/Concrete-Math.otf",
    "fonts/DejaVuSans-Oblique.ttf",
    "fonts/DejaVuSans.ttf",
    "fonts/Fraunces-Italic[SOFT,WONK,opsz,wght].ttf",
    "fonts/Fraunces[SOFT,WONK,opsz,wght].ttf",
    "fonts/Garamond-Math.otf",
    "fonts/HKGrotesk-BlackItalic.ttf",
    "fonts/HKGrotesk-Bold.ttf",
    "fonts/HKGrotesk-BoldItalic.ttf",
    "fonts/HKGrotesk-ExtraBold.ttf",
    "fonts/HKGrotesk-ExtraBoldItalic.ttf",
    "fonts/HKGrotesk-ExtraLight.ttf",
    "fonts/HKGrotesk-ExtraLightItalic.ttf",
    "fonts/HKGrotesk-Italic.ttf",
    "fonts/HKGrotesk-Light.ttf",
    "fonts/HKGrotesk-LightItalic.ttf",
    "fonts/HKGrotesk-Medium.ttf",
    "fonts/HKGrotesk-MediumItalic.ttf",
    "fonts/HKGrotesk-Regular.ttf",
    "fonts/HKGrotesk-SemiBold.ttf",
    "fonts/HKGrotesk-SemiBoldItalic.ttf",
    "fonts/HKGrotesk-Thin.ttf",
    "fonts/IBMPlexMath-Regular.otf",
    "fonts/IBMPlexSans-Bold.ttf",
    "fonts/IBMPlexSans-Light.ttf",
    "fonts/IBMPlexSans-Medium.ttf",
    "fonts/IBMPlexSans-Regular.ttf",
    "fonts/IBMPlexSansCondensed-Regular.ttf",
    "fonts/IBMPlexSansDevanagari-Regular.ttf",
    "fonts/IBMPlexSerif-Regular.ttf",
    "fonts/InriaSerif-Bold.ttf",
    "fonts/InriaSerif-BoldItalic.ttf",
    "fonts/InriaSerif-Italic.ttf",
    "fonts/InriaSerif-Regular.ttf",
    "fonts/LibertinusMath-Regular.otf",
    "fonts/MonaSansVF[wdth,wght,opsz,ital].ttf",
    "fonts/NotoColorEmoji-Regular-CBDT.subset.ttf",
    "fonts/NotoColorEmoji-Regular-COLR.subset.ttf",
    "fonts/NotoSans-Regular.ttf",
    "fonts/NotoSansArabic-Regular.ttf",
    "fonts/NotoSansMath-Regular.ttf",
    "fonts/NotoSansSymbols2-Regular.ttf",
    "fonts/NotoSansThai-Regular.ttf",
    "fonts/NotoSerifCJKjp-Regular.otf",
    "fonts/NotoSerifCJKkr-Regular.otf",
    "fonts/NotoSerifCJKsc-Bold.otf",
    "fonts/NotoSerifCJKsc-Regular.otf",
    "fonts/NotoSerifCJKtc-Bold.otf",
    "fonts/NotoSerifCJKtc-Regular.otf",
    "fonts/NotoSerifHebrew-Bold.ttf",
    "fonts/NotoSerifHebrew-Regular.ttf",
    "fonts/PTSans-Regular.ttf",
    "fonts/PennstanderMath-Regular.otf",
    "fonts/Roboto-Regular.ttf",
    "fonts/RobotoFlex-VariableFont_GRAD,XOPQ,XTRA,YOPQ,YTAS,YTDE,YTFI,YTLC,YTUC,opsz,slnt,wdth,wght.ttf",
    "fonts/STIXTwoMath-Regular.otf",
    "fonts/SourceSerif4-Regular.otf",
    "fonts/SourceSerif4Variable-Italic.otf",
    "fonts/SourceSerif4Variable-Roman.otf",
    "fonts/TwitterColorEmoji.ttf",
    "fonts/Ubuntu-Regular.ttf",
    "fonts/XITSMath-Regular.otf",
    "fonts/texgyrebonum-math.otf",
    "icons/12-tooltip.svg",
    "icons/16-check.svg",
    "icons/16-chevron-right.svg",
    "icons/16-close.svg",
    "icons/16-code.svg",
    "icons/16-copy.svg",
    "icons/16-docs-dark.svg",
    "icons/16-hamburger-dark.svg",
    "icons/16-link.svg",
    "icons/16-search-gray.svg",
    "icons/16-toggle.svg",
    "icons/16-warn.svg",
    "icons/32-reference-c.svg",
    "icons/32-tutorial-c.svg",
    "images/bad.svg",
    "images/base14-fonts.pdf",
    "images/chart-bad-deuteranopia.png",
    "images/chart-bad-regular.png",
    "images/chart-good.png",
    "images/chinese.svg",
    "images/color-contrast.png",
    "images/cylinder.svg",
    "images/diagram.svg",
    "images/diagrams.pdf",
    "images/docs.svg",
    "images/f2t.jpg",
    "images/f2t.png",
    "images/glacier.jpg",
    "images/graph.png",
    "images/heron.jpg",
    "images/linked.svg",
    "images/logo.svg",
    "images/lynx.jpg",
    "images/matplotlib.pdf",
    "images/molecular.jpg",
    "images/monkey.svg",
    "images/pattern.svg",
    "images/relative.svg",
    "images/rhino.png",
    "images/small.gif",
    "images/small.jpeg",
    "images/small.jpg",
    "images/small.png",
    "images/small.svg",
    "images/small.webp",
    "images/star.pdf",
    "images/tetrahedron.svg",
    "images/tiger.jpg",
    "images/typing.jpg",
    "images/typst.svg",
    "latex/unicode-math-table.tex",
    "plugins/hello-mut.wasm",
    "plugins/hello.wasm",
    "plugins/plugin-oob.wasm",
    "screenshots/1-writing-app.png",
    "screenshots/1-writing-upload.png",
    "screenshots/2-formatting-autocomplete.png",
    "screenshots/3-advanced-paper.png",
    "screenshots/3-advanced-team-settings.png",
    "syntaxes/SExpressions.sublime-syntax",
    "text/bad.txt",
    "text/emoji-zwj-sequences.txt",
    "text/example.html",
    "text/hello.txt",
    "themes/halcyon.tmTheme",
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;

    #[test]
    fn test_unix_like() {
        assert!(get("data/zoo.csv").is_some());
        assert!(get("data/zoos.csv").is_none());
    }

    #[test]
    fn test_windows_like() {
        assert!(get("data\\zoo.csv").is_some());
        assert!(get("data\\zoos.csv").is_none());
    }

    #[test]
    fn test_list_sorted() {
        for window in FILES.windows(2) {
            let (a, _) = window[0];
            let (b, _) = window[1];
            if a > b {
                panic!("{a:?} and {b:?} are out of order");
            }
        }
    }

    #[test]
    fn test_all_files_included() {
        let root = Path::new("files");
        walk(root, &mut |path| {
            let stringified = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace(std::path::MAIN_SEPARATOR_STR, "/");
            let data = std::fs::read(&path).unwrap();
            if get(&stringified) != Some(data.as_slice()) {
                panic!("{} is not listed in {}", path.display(), file!());
            }
        })
    }

    fn walk(dir: &Path, f: &mut impl FnMut(PathBuf)) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, f);
            } else if let Some(stem) = path.file_stem()
                && let Some(stem_str) = stem.to_str()
                && !stem_str.starts_with(".")
            {
                f(path);
            }
        }
    }
}
