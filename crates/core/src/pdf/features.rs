use super::CombineOptions;
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary, text_string};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};

fn signature(d: &Dictionary) -> bool {
    d.has(b"ByteRange") && d.has(b"Contents")
}

pub(super) fn signed(doc: &Document) -> bool {
    doc.objects
        .values()
        .filter_map(|o| o.as_dict().ok())
        .any(|d| {
            signature(d)
                || d.get_deref(b"V", doc)
                    .and_then(Object::as_dict)
                    .is_ok_and(signature)
        })
}

#[derive(Default)]
pub(super) struct Features {
    chapters: Vec<ObjectId>,
    fields: Vec<Object>,
    fonts: Dictionary,
    need_appearances: bool,
    attachments: BTreeMap<String, ObjectId>,
}

impl Features {
    pub(super) fn import(
        &mut self,
        doc: &mut Document,
        path: &Path,
        index: usize,
        bytes: Vec<u8>,
        options: CombineOptions,
    ) -> Result<(), String> {
        if options.attach_signed && signed(doc) {
            self.attach(doc, path, bytes);
        }
        if options.bookmarks {
            resolve_destinations(doc);
            let title = path.file_stem().unwrap_or_default().to_string_lossy();
            let page = doc.page_iter().next().ok_or("Missing first page")?;
            // Reuse the old root as a chapter. Existing child Parent links stay valid.
            let root = doc
                .catalog()
                .ok()
                .and_then(|c| c.get(b"Outlines").ok())
                .and_then(|v| v.as_reference().ok())
                .filter(|id| doc.get_dictionary(*id).is_ok())
                .unwrap_or_else(|| doc.add_object(Dictionary::new()));
            let chapter = doc.get_dictionary_mut(root).map_err(|e| e.to_string())?;
            chapter.remove(b"Type");
            chapter.set("Title", text_string(&title));
            chapter.set(
                "Dest",
                vec![Object::Reference(page), Object::Name(b"Fit".to_vec())],
            );
            if chapter.has(b"First") {
                let count = chapter
                    .get(b"Count")
                    .and_then(Object::as_i64)
                    .unwrap_or(1)
                    .max(1);
                chapter.set("Count", -count);
            }
            self.chapters.push(root);
        }
        self.import_forms(doc, index, options.forms)
    }

    fn attach(&mut self, doc: &mut Document, path: &Path, bytes: Vec<u8>) {
        let mut name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let mut i = 1;
        while self.attachments.contains_key(&name) {
            name = format!(
                "{} ({i}).pdf",
                path.file_stem().unwrap_or_default().to_string_lossy()
            );
            i += 1;
        }
        let stream=doc.add_object(Stream::new(dictionary!{
            "Type"=>"EmbeddedFile","Subtype"=>"application/pdf","Params"=>dictionary!{"Size"=>bytes.len() as i64}
        },bytes));
        let spec = doc.add_object(
            dictionary! {"Type"=>"Filespec","F"=>text_string(&name),"UF"=>text_string(&name),
            "EF"=>dictionary!{"F"=>stream,"UF"=>stream}},
        );
        self.attachments.insert(name, spec);
    }

    fn import_forms(&mut self, doc: &mut Document, index: usize, keep: bool) -> Result<(), String> {
        // A signature belongs to the original byte ranges, never to this document.
        let signed_fields: Vec<_> = doc
            .objects
            .iter()
            .filter_map(|(id, o)| {
                let d = o.as_dict().ok()?;
                d.get_deref(b"V", doc)
                    .and_then(Object::as_dict)
                    .is_ok_and(signature)
                    .then_some(*id)
            })
            .collect();
        for id in signed_fields {
            let d = doc.get_dictionary_mut(id).map_err(|e| e.to_string())?;
            d.remove(b"V");
            d.remove(b"AP");
        }
        if !keep {
            for obj in doc.objects.values_mut() {
                if let Ok(d) = obj.as_dict_mut()
                    && d.has(b"FT")
                {
                    let flags = d.get(b"Ff").and_then(Object::as_i64).unwrap_or(0);
                    d.set("Ff", flags | 1);
                }
            }
            return Ok(());
        }
        let Some(form) = doc
            .catalog()
            .ok()
            .and_then(|c| c.get_deref(b"AcroForm", doc).ok())
            .and_then(|o| o.as_dict().ok())
        else {
            return Ok(());
        };
        let Some(fields) = form
            .get_deref(b"Fields", doc)
            .and_then(Object::as_array)
            .ok()
            .filter(|v| !v.is_empty())
        else {
            return Ok(());
        };
        self.need_appearances |= form
            .get_deref(b"NeedAppearances", doc)
            .and_then(Object::as_bool)
            .unwrap_or(false);
        let fields = fields.clone();
        let mut group =
            dictionary! {"T"=>text_string(&format!("doc{index}")),"Kids"=>fields.clone()};
        for key in [b"DA".as_slice(), b"Q"] {
            if let Ok(val) = form.get_deref(key, doc) {
                group.set(key.to_vec(), val.clone())
            }
        }
        // Default appearances refer to fonts by local resource name. Isolate
        // those names as well as the fields so editors use the right font.
        let mut renamed = BTreeMap::new();
        if let Ok(fonts) = form
            .get_deref(b"DR", doc)
            .and_then(Object::as_dict)
            .and_then(|dr| dr.get_deref(b"Font", doc))
            .and_then(Object::as_dict)
        {
            for (name, font) in fonts.iter() {
                let unique = format!("D{index}F{}", renamed.len()).into_bytes();
                self.fonts.set(unique.clone(), font.clone());
                renamed.insert(name.clone(), unique);
            }
        }
        let parent = doc.add_object(group);
        for field in fields {
            let id = field
                .as_reference()
                .map_err(|_| "Invalid form field reference")?;
            doc.get_dictionary_mut(id)
                .map_err(|e| e.to_string())?
                .set("Parent", parent);
        }
        if !renamed.is_empty() {
            for obj in doc.objects.values_mut() {
                if let Ok(d) = obj.as_dict_mut()
                    && let Ok(da) = d.get(b"DA").and_then(Object::as_str)
                    && let Ok(mut content) = lopdf::content::Content::decode(da)
                {
                    for op in &mut content.operations {
                        if op.operator == "Tf"
                            && let Some(Object::Name(name)) = op.operands.first_mut()
                            && let Some(new) = renamed.get(name)
                        {
                            *name = new.clone();
                        }
                    }
                    if let Ok(encoded) = content.encode() {
                        d.set("DA", Object::string_literal(encoded));
                    }
                }
            }
        }
        self.fields.push(parent.into());
        Ok(())
    }

    pub(super) fn finish(mut self, out: &mut Document, catalog: &mut Dictionary) {
        if let (Some(first), Some(last)) = (self.chapters.first(), self.chapters.last()) {
            let root = out.add_object(dictionary! {
                "Type"=>"Outlines", "First"=>*first, "Last"=>*last,
                "Count"=>self.chapters.len() as i64
            });
            for (i, id) in self.chapters.iter().enumerate() {
                if let Ok(d) = out.get_dictionary_mut(*id) {
                    d.set("Parent", root);
                    if i > 0 {
                        d.set("Prev", self.chapters[i - 1]);
                    }
                    if let Some(next) = self.chapters.get(i + 1) {
                        d.set("Next", *next);
                    }
                }
            }
            catalog.set("Outlines", root);
        }
        if !self.fields.is_empty() {
            let mut form = dictionary! {"Fields"=>self.fields};
            // Some producers supply no default appearance for text fields.
            let helvetica = out.add_object(dictionary! {
                "Type"=>"Font", "Subtype"=>"Type1", "BaseFont"=>"Helvetica",
                "Encoding"=>"WinAnsiEncoding"
            });
            self.fonts.set("Helv", helvetica);
            form.set("DR", dictionary! {"Font"=>self.fonts});
            form.set("DA", Object::string_literal("/Helv 0 Tf 0 g"));
            if self.need_appearances {
                form.set("NeedAppearances", true);
            }
            catalog.set("AcroForm", out.add_object(form));
        }
        if !self.attachments.is_empty() {
            let mut names: Vec<_> = self
                .attachments
                .into_iter()
                .map(|(name, id)| (text_string(&name), id))
                .collect();
            names.sort_by(|a, b| {
                a.0.as_str()
                    .unwrap_or_default()
                    .cmp(b.0.as_str().unwrap_or_default())
            });
            let pairs: Vec<_> = names
                .into_iter()
                .flat_map(|(key, id)| [key, Object::Reference(id)])
                .collect();
            catalog.set(
                "Names",
                dictionary! {"EmbeddedFiles"=>out.add_object(dictionary!{"Names"=>pairs})},
            );
        }
    }
}

// Resolve names against each source before combining. Two PDFs may both
// define "Chapter1" and point it to entirely different pages.
fn resolve_destinations(doc: &mut Document) {
    let Ok(catalog) = doc.catalog() else { return };
    let mut targets = BTreeMap::new();
    let mut add = |name: &[u8], target: &Object| {
        if let Ok((_, value)) = doc.dereference(target) {
            let dest = value
                .as_dict()
                .ok()
                .and_then(|d| d.get_deref(b"D", doc).ok())
                .unwrap_or(value);
            if dest.as_array().is_ok() {
                targets.insert(name.to_vec(), dest.clone());
            }
        }
    };
    if let Ok(legacy) = catalog.get_deref(b"Dests", doc).and_then(Object::as_dict) {
        for (name, target) in legacy.iter() {
            add(name, target);
        }
    }
    if let Ok(root) = catalog
        .get_deref(b"Names", doc)
        .and_then(Object::as_dict)
        .and_then(|d| d.get(b"Dests"))
    {
        let mut pending = vec![root];
        let mut visited = HashSet::new();
        while let Some(node) = pending.pop() {
            let Ok((id, obj)) = doc.dereference(node) else {
                continue;
            };
            if id.is_some_and(|id| !visited.insert(id)) {
                continue;
            }
            let Ok(tree) = obj.as_dict() else { continue };
            if let Ok(kids) = tree.get_deref(b"Kids", doc).and_then(Object::as_array) {
                pending.extend(kids);
            }
            if let Ok(names) = tree.get_deref(b"Names", doc).and_then(Object::as_array) {
                for pair in names.as_chunks::<2>().0 {
                    if let Ok(name) = pair[0].as_str() {
                        add(name, &pair[1]);
                    }
                }
            }
        }
    }
    if targets.is_empty() {
        return;
    }
    let resolve = |d: &mut Dictionary, key: &[u8]| {
        if let Ok(Object::Name(name) | Object::String(name, _)) = d.get(key)
            && let Some(target) = targets.get(name)
        {
            d.set(key.to_vec(), target.clone());
        }
    };
    let action = |d: &mut Dictionary| {
        if d.get(b"S").and_then(Object::as_name).ok() == Some(b"GoTo") {
            resolve(d, b"D");
        }
    };
    for obj in doc.objects.values_mut() {
        if let Ok(d) = obj.as_dict_mut() {
            resolve(d, b"Dest");
            action(d);
            if let Ok(Object::Dictionary(a)) = d.get_mut(b"A") {
                action(a);
            }
        }
    }
}
