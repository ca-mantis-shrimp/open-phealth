use anyhow::{bail, Context, Result};
use oxigraph::io::{RdfFormat, RdfParser};
use oxigraph::model::NamedNode;
use std::fs::File;
use std::path::Path;

use crate::store;

pub const GRAPH_FOODON: &str = "phealth:ontology:foodon";
pub const GRAPH_EXMO: &str = "phealth:ontology:exmo";
pub const GRAPH_DATA: &str = "phealth:data";

pub fn run(ontologies_dir: &Path) -> Result<()> {
    if store::is_initialized() {
        bail!("already initialized — run with --force to re-index");
    }

    let store = store::open_store()?;

    load_ontology(&store, &ontologies_dir.join("foodon.owl"), GRAPH_FOODON)?;
    load_ontology(&store, &ontologies_dir.join("exmo.owl"), GRAPH_EXMO)?;

    println!("initialized phealth store at {:?}", store::data_dir()?);
    Ok(())
}

fn load_ontology(store: &oxigraph::store::Store, path: &Path, graph_iri: &str) -> Result<()> {
    let graph = NamedNode::new(graph_iri)
        .with_context(|| format!("invalid graph IRI: {graph_iri}"))?;

    let parser = RdfParser::from_format(RdfFormat::RdfXml)
        .without_named_graphs()
        .with_default_graph(graph);

    let file = File::open(path)
        .with_context(|| format!("could not open ontology file: {}", path.display()))?;

    store
        .load_from_reader(parser, file)
        .with_context(|| format!("failed to load ontology from {}", path.display()))?;

    println!("loaded {}", path.display());
    Ok(())
}
