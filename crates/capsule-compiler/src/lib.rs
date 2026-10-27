// trace: BRN-0025 REQ-0024 ARC-0009 IMP-0007
// trace: BRN-0007 BRN-0010 BRN-0011 BRN-0012 BRN-0013 BRN-0015 BRN-0016 BRN-0019 BRN-0021 BRN-0027 BRN-0030 BRN-0038 REQ-0007 REQ-0010 REQ-0011 REQ-0012 REQ-0014
//! S3 stage one: native parse and schema checks. Semantic phases remain explicitly unavailable.
mod pattern;
mod schema;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
pub(crate) fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
pub(crate) fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}
pub(crate) fn entries(v: &Value) -> impl Iterator<Item = (&String, &Value)> {
    v.as_object().into_iter().flat_map(|m| m.iter())
}
pub(crate) fn json_files(path: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(path)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|x| x.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    Parse,
    Schema,
    Resolve,
    Types,
    Logic,
    Text,
}
impl Phase {
    pub fn name(self) -> &'static str {
        match self {
            Self::Parse => "parse",
            Self::Schema => "schema",
            Self::Resolve => "resolve",
            Self::Types => "types",
            Self::Logic => "logic",
            Self::Text => "text",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub phase: Phase,
    pub code: &'static str,
    pub capsule: String,
    pub path: String,
    pub message: String,
    pub fix: String,
    pub nearest: Vec<String>,
}
impl Diagnostic {
    pub fn new(
        phase: Phase,
        code: &'static str,
        capsule: &str,
        path: &str,
        message: impl Into<String>,
    ) -> Self {
        Self {
            phase,
            code,
            capsule: capsule.into(),
            path: path.into(),
            message: message.into(),
            fix: "Correct the named field to satisfy the schema and catalogue.".into(),
            nearest: vec![],
        }
    }
    pub fn json(&self) -> Value {
        json!({"phase":self.phase.name(),"code":self.code,"capsule":self.capsule,"path":self.path,"message":self.message,"fix":self.fix,"nearest":self.nearest})
    }
}
#[derive(Debug)]
pub struct Report {
    pub refusals: Vec<Diagnostic>,
    pub skipped: Vec<&'static str>,
    pub documents: usize,
}
impl Report {
    pub fn accepted(&self) -> bool {
        self.refusals.is_empty()
    }
}
pub struct Options {
    pub root: PathBuf,
    pub inputs: Vec<PathBuf>,
    pub world_revision: u64,
    pub corpus_entry: Option<PathBuf>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            root: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../capsuleer-schemas"),
            inputs: vec![],
            world_revision: 0,
            corpus_entry: None,
        }
    }
}
fn stop(errors: Vec<Diagnostic>, documents: usize) -> Report {
    let phase = errors.iter().map(|d| d.phase).min();
    Report {
        skipped: [
            Phase::Schema,
            Phase::Resolve,
            Phase::Types,
            Phase::Logic,
            Phase::Text,
        ]
        .into_iter()
        .filter(|p| phase.is_some_and(|f| *p > f))
        .map(Phase::name)
        .collect(),
        refusals: errors,
        documents,
    }
}
pub fn check(options: &Options) -> Report {
    let mut errors = vec![];
    let schemas = schema::Schemas::load(&options.root, &mut errors);
    let mut paths = vec![
        options.root.join("catalogue/settings.json"),
        options.root.join("catalogue/setting-ledger.json"),
        options.root.join("catalogue/text.en-GB.json"),
        options.root.join("catalogue/core.json"),
    ];
    paths.extend(json_files(&options.root.join("themes")));
    let valid = json_files(&options.root.join("examples/valid"));
    let selected = options
        .corpus_entry
        .as_ref()
        .and_then(|p| p.canonicalize().ok());
    for p in valid {
        if selected
            .as_ref()
            .is_none_or(|x| Some(x) != p.canonicalize().ok().as_ref())
        {
            paths.push(p)
        }
    }
    if let Some(p) = &options.corpus_entry {
        paths.push(p.clone())
    }
    paths.extend(options.inputs.iter().cloned());
    let mut documents = vec![];
    for p in paths {
        match fs::read(&p)
            .map_err(|e| e.to_string())
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).map_err(|e| e.to_string()))
        {
            Ok(v) => documents.push((p.display().to_string(), v)),
            Err(e) => errors.push(Diagnostic::new(
                Phase::Parse,
                "P_JSON",
                "",
                &p.display().to_string(),
                e,
            )),
        }
    }
    let count = documents.len();
    let index = match fs::read(options.root.join("schemas/index.json"))
        .map_err(|e| e.to_string())
        .and_then(|b| serde_json::from_slice::<Value>(&b).map_err(|e| e.to_string()))
    {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(Diagnostic::new(
                Phase::Parse,
                "P_JSON",
                "",
                "schemas/index.json",
                e,
            ));
            None
        }
    };
    if errors.iter().any(|e| e.phase == Phase::Parse) {
        errors.retain(|e| e.phase == Phase::Parse);
        return stop(errors, count);
    }
    if let Some(index) = index {
        errors.extend(schemas.index(&index, "schemas/index.json"));
    }
    for (path, doc) in &documents {
        errors.extend(schemas.structure(doc, path));
    }
    if !errors.is_empty() {
        return stop(errors, count);
    }
    // A schema-valid document is not a checked world. Never accept while semantic phases are missing.
    let mut refusal=Diagnostic::new(Phase::Resolve,"C_PHASE_UNIMPLEMENTED","","$","Rust resolve, types, logic and text checks have not been ported; this spike cannot accept a world.");
    refusal.fix="Complete the semantic port and pass the differential corpus before using capc as a build gate.".into();
    stop(vec![refusal], count)
}
