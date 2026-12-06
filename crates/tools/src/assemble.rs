//! Putting a design together, and taking it apart (interface 7, "the one function beside the
//! handlers"; detailed design 11, file `assemble.rs`).
//!
//! `host` opens the store with the key spaces `graph` names, and hands it here; for a store it has
//! just made, also the new design's id and name, which `graph` writes in the store's first commit
//! (detailed design 13, choice R2). `views` is registered with the definitions `kinds` hands it
//! (choice V1). Build 1 of 8 registers no kind's rules yet and attaches no text index: those come with
//! the builds that use them.

/// An open design. `host` holds it without looking inside it.
#[derive(Debug)]
pub struct Assembled {
    design: graph::Design,
    views: views::Views,
}

/// The key spaces `graph` names, for `host` to open a store with (interface 1: "named by `graph`").
pub fn key_spaces() -> Vec<store::KeySpace> {
    graph::key_spaces()
}

/// Put a design together from an open store.
pub fn put_together(
    store: store::Store,
    new: Option<(String, String)>,
) -> Result<Assembled, String> {
    let identity = new.map(|(id, name)| graph::Identity::new(id, name));
    let design = graph::Design::from_store(store, identity).map_err(|e| e.to_string())?;
    let views =
        views::Views::register(&design, kinds::view_definitions()).map_err(|e| e.to_string())?;
    design.seal();
    Ok(Assembled { design, views })
}

impl Assembled {
    /// The open design.
    pub fn design(&self) -> &graph::Design {
        &self.design
    }

    /// The results kept current from each commit.
    pub fn views(&self) -> &views::Views {
        &self.views
    }

    /// The design's id.
    pub fn id(&self) -> String {
        self.design.identity().id
    }

    /// The design's name.
    pub fn name(&self) -> String {
        self.design.identity().name
    }

    /// Take the design apart: the store, ready to close.
    pub fn take_apart(self) -> Result<store::Store, String> {
        self.design
            .into_store()
            .map_err(|_| "the design is still in use".to_string())
    }
}
