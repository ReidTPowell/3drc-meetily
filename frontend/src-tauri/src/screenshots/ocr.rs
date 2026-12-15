//! Windows OCR is local. Only its extracted text is supplied to the summary model.
use std::{io::Cursor, path::Path};
use windows::{
    Globalization::Language,
    Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat},
    Media::Ocr::OcrEngine,
    Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
    Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
};

pub fn recognize(path: &Path) -> Result<String, String> {
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }
        .map_err(|_| "Local Windows OCR could not initialize.".to_string())?;
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { RoUninitialize() };
        }
    }
    let _apartment = Apartment;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .or_else(|_| OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&"en-US".into())?))
        .map_err(|_| {
            "A Windows OCR language pack is required (for example English).".to_string()
        })?;
    let limit = OcrEngine::MaxImageDimension().unwrap_or(4096).min(4096);
    let image =
        image::open(path).map_err(|_| "The screenshot could not be read for OCR.".to_string())?;
    let image = if image.width() > limit || image.height() > limit {
        image.resize(limit, limit, image::imageops::FilterType::Lanczos3)
    } else {
        image
    };
    let mut bytes = Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|_| "Could not prepare the screenshot for OCR.".to_string())?;
    let recognize = || -> windows::core::Result<String> {
        let stream = InMemoryRandomAccessStream::new()?;
        let writer = DataWriter::CreateDataWriter(&stream)?;
        writer.WriteBytes(bytes.get_ref())?;
        writer.StoreAsync()?.join()?;
        writer.FlushAsync()?.join()?;
        stream.Seek(0)?;
        let decoder = BitmapDecoder::CreateAsync(&stream)?.join()?;
        let bitmap = decoder
            .GetSoftwareBitmapConvertedAsync(
                BitmapPixelFormat::Bgra8,
                BitmapAlphaMode::Premultiplied,
            )?
            .join()?;
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        Ok(result.Text()?.to_string())
    };
    recognize().map_err(|_| "Windows OCR could not read this screenshot.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires an installed Windows English OCR language pack"]
    fn reads_synthetic_scientific_text_locally() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ocr.png");
        std::fs::write(
            &path,
            include_bytes!("../../../tests/fixtures/scientific-ocr.png"),
        )
        .unwrap();
        let text = recognize(&path).unwrap().to_lowercase();
        assert!(
            text.contains("cohort"),
            "Synthetic OCR did not recover the heading"
        );
        assert!(text.contains("42"));
        assert!(text.contains("validate"));
    }
}
