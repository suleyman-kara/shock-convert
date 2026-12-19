use lopdf::{Dictionary, Document, Object, decode_text_string, dictionary, text_string};
use shock_convert_core::pdf::{CombineOptions, combine_with, inspect};
use std::fs;
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);
impl Fixture {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "shock-pdf-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn merge(&self, options: CombineOptions) -> Document {
        let paths = [self.0.join("Örnek.pdf"), self.0.join("Other.pdf")];
        for (i, path) in paths.iter().enumerate() {
            source(path, i);
        }
        let output = combine_with(&paths, &self.0.join("out.pdf"), options, |_| true).unwrap();
        Document::load(output).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn source(path: &Path, index: usize) {
    let mut doc = Document::with_version("1.7");
    let tree = doc.new_object_id();
    let field = doc.add_object(dictionary! {
        "Type"=>"Annot","Subtype"=>"Widget","FT"=>"Tx","T"=>text_string("Name"),
        "V"=>text_string(&format!("value{index}")),"DA"=>text_string("/F1 12 Tf 0 g")
    });
    let mut fields = vec![Object::Reference(field)];
    // Structural signature fixture. It does not claim to contain a valid certificate.
    if index == 0 {
        let signature = doc.add_object(dictionary! {
            "Type"=>"Sig", "ByteRange"=>vec![0.into(),10.into(),50.into(),10.into()],
            "Contents"=>Object::string_literal("fixture")
        });
        fields.push(doc.add_object(dictionary!{
            "Type"=>"Annot","Subtype"=>"Widget","FT"=>"Sig","T"=>text_string("Approval"),"V"=>signature
        }).into());
    }
    let page = doc.add_object(dictionary! {"Type"=>"Page","Parent"=>tree,"Annots"=>fields.clone()});
    doc.objects.insert(
        tree,
        dictionary! {"Type"=>"Pages","Count"=>1,"Kids"=>vec![page.into()],
        "MediaBox"=>vec![0.into(),0.into(),300.into(),400.into()]}
        .into(),
    );
    let root = doc.new_object_id();
    let child = doc.add_object(
        dictionary! {"Title"=>text_string("Intro"),"Parent"=>root,"Dest"=>text_string("same")},
    );
    doc.objects.insert(
        root,
        dictionary! {"Type"=>"Outlines","First"=>child,"Last"=>child,"Count"=>1}.into(),
    );
    let font=doc.add_object(dictionary!{"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>if index==0{"Courier"}else{"Helvetica"}});
    let catalog=doc.add_object(dictionary!{
        "Type"=>"Catalog","Pages"=>tree,"Outlines"=>root,
        "Names"=>dictionary!{"Dests"=>dictionary!{"Names"=>vec![text_string("same"),Object::Array(vec![page.into(),Object::Name(b"Fit".to_vec())])]}},
        "AcroForm"=>dictionary!{"Fields"=>fields,"DR"=>dictionary!{"Font"=>dictionary!{"F1"=>font}}}
    });
    doc.trailer.set("Root", catalog);
    doc.save(path).unwrap();
}

fn dict<'a>(doc: &'a Document, d: &'a Dictionary, key: &[u8]) -> &'a Dictionary {
    d.get_deref(key, doc).unwrap().as_dict().unwrap()
}

#[test]
fn bookmarks_resolve_per_source_and_fields_remain_independent() {
    let fixture = Fixture::new("structure");
    let doc = fixture.merge(CombineOptions::default());
    let cat = doc.catalog().unwrap();
    assert!(!cat.has(b"Names"));
    let outlines = dict(&doc, cat, b"Outlines");
    let chapters = [
        dict(&doc, outlines, b"First"),
        dict(&doc, outlines, b"Last"),
    ];
    let form = dict(&doc, cat, b"AcroForm");
    let fields = form.get(b"Fields").unwrap().as_array().unwrap();
    let mut fonts = Vec::new();
    for (i, page) in doc.page_iter().enumerate() {
        let chapter = chapters[i];
        assert_eq!(
            decode_text_string(chapter.get(b"Title").unwrap()).unwrap(),
            ["Örnek", "Other"][i]
        );
        let child = dict(&doc, chapter, b"First");
        for item in [chapter, child] {
            assert_eq!(
                item.get(b"Dest").unwrap().as_array().unwrap()[0]
                    .as_reference()
                    .unwrap(),
                page
            );
        }
        let group = doc
            .get_dictionary(fields[i].as_reference().unwrap())
            .unwrap();
        assert_eq!(
            decode_text_string(group.get(b"T").unwrap()).unwrap(),
            format!("doc{}", i + 1)
        );
        let field = doc
            .get_dictionary(
                group.get(b"Kids").unwrap().as_array().unwrap()[0]
                    .as_reference()
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(
            field.get(b"Parent").unwrap().as_reference().unwrap(),
            fields[i].as_reference().unwrap()
        );
        assert_eq!(
            decode_text_string(field.get(b"V").unwrap()).unwrap(),
            format!("value{i}")
        );
        fonts.push(decode_text_string(field.get(b"DA").unwrap()).unwrap());
    }
    assert_ne!(fonts[0], fonts[1]);
}

#[test]
fn only_signed_originals_are_embedded_byte_for_byte() {
    let fixture = Fixture::new("signed");
    let doc = fixture.merge(CombineOptions {
        attach_signed: true,
        ..Default::default()
    });
    let original = fixture.0.join("Örnek.pdf");
    assert!(inspect(&original).unwrap().signed);
    assert!(!inspect(&fixture.0.join("Other.pdf")).unwrap().signed);
    assert!(!inspect(&fixture.0.join("out.pdf")).unwrap().signed);
    let names = dict(&doc, doc.catalog().unwrap(), b"Names");
    let entries = dict(&doc, names, b"EmbeddedFiles")
        .get(b"Names")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(decode_text_string(&entries[0]).unwrap(), "Örnek.pdf");
    let spec = doc
        .get_dictionary(entries[1].as_reference().unwrap())
        .unwrap();
    let stream = dict(&doc, spec, b"EF")
        .get_deref(b"F", &doc)
        .unwrap()
        .as_stream()
        .unwrap();
    assert_eq!(stream.content, fs::read(original).unwrap());
}

#[test]
fn optional_features_can_be_disabled() {
    let fixture = Fixture::new("off");
    let doc = fixture.merge(CombineOptions {
        bookmarks: false,
        forms: false,
        attach_signed: false,
    });
    for key in [b"Outlines".as_slice(), b"AcroForm", b"Names"] {
        assert!(!doc.catalog().unwrap().has(key));
    }
    assert_eq!(doc.page_iter().count(), 2);
}
