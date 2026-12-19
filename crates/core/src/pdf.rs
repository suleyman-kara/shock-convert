//! Join whole page trees to preserve inherited resources, sizes and rotation.
use crate::reserve_output;
use lopdf::{Document, Object, dictionary};
use std::path::{Path, PathBuf};

mod features;
use features::Features;

#[derive(Clone, Copy, Debug)]
pub struct CombineOptions {
    pub bookmarks: bool,
    pub forms: bool,
    pub attach_signed: bool,
}

impl Default for CombineOptions {
    fn default() -> Self {
        Self {
            bookmarks: true,
            forms: true,
            attach_signed: false,
        }
    }
}

fn load(path: &Path) -> Result<(Document, Vec<u8>), String> {
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
    {
        return Err("Only PDF files are supported.".into());
    }
    // The embedded original must come from exactly the bytes we inspected.
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let doc = Document::load_mem(&bytes).map_err(|e| format!("Cannot open PDF: {e}"))?;
    if doc.trailer.has(b"Encrypt") || doc.encryption_state.is_some() {
        return Err("Encrypted PDFs are unsupported.".into());
    }
    if doc.page_iter().next().is_none() {
        return Err("No readable pages.".into());
    }
    Ok((doc, bytes))
}

pub struct Info {
    pub pages: usize,
    pub signed: bool,
}
pub fn inspect(path: &Path) -> Result<Info, String> {
    let (doc, _) = load(path)?;
    Ok(Info {
        pages: doc.page_iter().count(),
        signed: features::signed(&doc),
    })
}

/// Keep the caller's order. Returning false from progress cancels before commit.
pub fn combine(
    files: &[PathBuf],
    target: &Path,
    progress: impl FnMut(usize) -> bool,
) -> Result<PathBuf, String> {
    combine_with(files, target, CombineOptions::default(), progress)
}

pub fn combine_with(
    files: &[PathBuf],
    target: &Path,
    options: CombineOptions,
    mut progress: impl FnMut(usize) -> bool,
) -> Result<PathBuf, String> {
    if files.len() < 2 {
        return Err("Select at least two PDFs.".into());
    }
    if !target
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("pdf"))
        || target.file_stem().is_none()
    {
        return Err("Choose a filename ending in .pdf.".into());
    }
    let mut out = Document::with_version("1.7");
    let root = out.new_object_id();
    let mut kids = Vec::new();
    let mut count = 0i64;
    let mut features = Features::default();
    for (i, path) in files.iter().enumerate() {
        if !progress(i) {
            return Err("Cancelled.".into());
        }
        let (mut doc, bytes) = load(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if doc.version == "2.0" {
            out.version = doc.version.clone();
        }
        doc.renumber_objects_with(out.max_id + 1);
        let pages = doc
            .catalog()
            .and_then(|c| c.get(b"Pages"))
            .and_then(Object::as_reference)
            .map_err(|e| format!("{}: invalid page tree: {e}", path.display()))?;
        let n = doc.page_iter().count() as i64;
        let tree = doc.get_dictionary_mut(pages).map_err(|e| e.to_string())?;
        tree.set("Parent", root);
        tree.set("Count", n);
        count += n;
        kids.push(Object::Reference(pages));
        features
            .import(&mut doc, path, i + 1, bytes, options)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        out.max_id = doc.max_id;
        out.objects.append(&mut doc.objects);
    }
    if !progress(files.len()) {
        return Err("Cancelled.".into());
    }
    out.objects.insert(
        root,
        dictionary! {"Type"=>"Pages","Kids"=>kids,"Count"=>count}.into(),
    );
    let mut catalog = dictionary! {"Type"=>"Catalog","Pages"=>root};
    features.finish(&mut out, &mut catalog);
    let catalog = out.add_object(catalog);
    out.trailer.set("Root", catalog);
    out.prune_objects();
    let reserved = reserve_output(target, None, "pdf").map_err(|e| e.to_string())?;
    out.save(reserved.path())
        .map_err(|e| format!("Cannot save PDF: {e}"))?;
    if !progress(files.len()) {
        return Err("Cancelled.".into());
    }
    reserved.commit().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combine_tree_order_collision_and_cleanup() {
        let dir = std::env::temp_dir().join(format!("shock-pdf-ş-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let files = ["10.pdf", "2.PDF"].map(|n| dir.join(n));
        for (file, width) in files.iter().zip([320, 640]) {
            let mut doc = Document::with_version("1.5");
            let tree = doc.new_object_id();
            let page = doc.add_object(dictionary! {"Type"=>"Page","Parent"=>tree});
            doc.objects.insert(tree,dictionary!{"Type"=>"Pages","Count"=>1,"Kids"=>vec![page.into()],"Rotate"=>90,"MediaBox"=>vec![0.into(),0.into(),width.into(),600.into()],"Resources"=>dictionary!{}}.into());
            let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>tree});
            doc.trailer.set("Root", root);
            doc.save(file).unwrap();
        }
        let target = dir.join("Combined.pdf");
        std::fs::write(&target, b"original").unwrap();
        let output = combine(&files, &target, |_| true).unwrap();
        assert_eq!(output, dir.join("Combined (1).pdf"));
        assert_eq!(std::fs::read(&target).unwrap(), b"original");
        let (doc, _) = load(&output).unwrap();
        assert_eq!(inspect(&output).unwrap().pages, 2);
        for (page, width) in doc.page_iter().zip([320, 640]) {
            let parent = doc
                .get_dictionary(page)
                .unwrap()
                .get(b"Parent")
                .unwrap()
                .as_reference()
                .unwrap();
            let tree = doc.get_dictionary(parent).unwrap();
            assert_eq!(tree.get(b"Rotate").unwrap().as_i64().unwrap(), 90);
            assert_eq!(
                tree.get(b"MediaBox").unwrap().as_array().unwrap()[2]
                    .as_i64()
                    .unwrap(),
                width
            );
        }
        assert!(combine(&files[..1], &target, |_| true).is_err());
        let mut calls = 0;
        assert!(
            combine(&files, &target, |_| {
                calls += 1;
                calls < 4
            })
            .is_err()
        );
        std::fs::write(&files[1], b"broken").unwrap();
        assert!(combine(&files, &target, |_| true).is_err());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 4);
        for path in files.into_iter().chain([output, target]) {
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }
}
