use std::fmt::{self, Write};

use crate::formatter::Formatter;

/// Defines a type.
#[derive(Debug, Clone)]
pub struct Type {
    name: String,
    generics: Vec<Type>,
}

impl Type {
    /// Return a new type with the given name.
    pub fn new(name: impl ToString) -> Self {
        Type {
            name: name.to_string(),
            generics: Vec::new(),
        }
    }

    /// Sort key used by `Scope`'s deterministic emission ordering: the type's bare name with any
    /// generic arguments and module path stripped (`foo::Bar<T>` -> `Bar`).
    pub fn key_for_sorting(&self) -> &str {
        let without_generics = match self.name.find('<') {
            Some(i) => &self.name[..i],
            None => &self.name,
        };
        match without_generics.rfind("::") {
            Some(index) => &without_generics[index + 2..],
            None => without_generics,
        }
    }

    /// Whether the type name carries generic arguments, e.g. `Vec<u8>`.
    pub fn name_has_generics(&self) -> bool {
        self.name.contains('<')
    }

    /// The sort key of this type's first generic argument, parsed from the name
    /// (`From<foo::Bar>` -> `Bar`). Used by `Impl::key_for_sorting`'s `From` special-case.
    pub fn first_generic_key(&self) -> Option<String> {
        let start = self.name.find('<')?;
        let end = self.name.rfind('>')?;
        if end <= start + 1 {
            return None;
        }
        let inner = &self.name[start + 1..end];
        // first top-level (depth-0) comma-separated argument
        let mut depth = 0usize;
        let mut arg = inner;
        for (i, c) in inner.char_indices() {
            match c {
                '<' => depth += 1,
                '>' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    arg = &inner[..i];
                    break;
                }
                _ => {}
            }
        }
        Some(Type::new(arg.trim()).key_for_sorting().to_string())
    }

    /// The type's generic arguments as built via [`generic`](Self::generic). Empty when generics
    /// are instead embedded in the name string (e.g. `Type::new("Vec<u8>")`).
    pub fn generics(&self) -> &[Type] {
        &self.generics
    }

    /// The type name with any generic arguments stripped but the module path kept
    /// (`core::convert::From<T>` -> `core::convert::From`).
    pub fn base_name(&self) -> &str {
        match self.name.find('<') {
            Some(i) => &self.name[..i],
            None => &self.name,
        }
    }

    /// Add a generic to the type.
    pub fn generic<T>(&mut self, ty: T) -> &mut Self
    where
        T: Into<Type>,
    {
        // Make sure that the name doesn't already include generics
        assert!(
            !self.name.contains("<"),
            "type name already includes generics"
        );

        self.generics.push(ty.into());
        self
    }

    /// Rewrite the `Type` with the provided path
    ///
    /// TODO: Is this needed?
    pub fn path(&self, path: impl ToString) -> Type {
        // TODO: This isn't really correct
        assert!(!self.name.contains("::"));

        let mut name = path.to_string();
        name.push_str("::");
        name.push_str(&self.name);

        Type {
            name,
            generics: self.generics.clone(),
        }
    }

    /// Formats the struct using the given formatter.
    pub fn fmt(&self, fmt: &mut Formatter<'_>) -> fmt::Result {
        write!(fmt, "{}", self.name)?;
        Type::fmt_slice(&self.generics, fmt)
    }

    fn fmt_slice(generics: &[Type], fmt: &mut Formatter<'_>) -> fmt::Result {
        if !generics.is_empty() {
            write!(fmt, "<")?;

            for (i, ty) in generics.iter().enumerate() {
                if i != 0 {
                    write!(fmt, ", ")?
                }
                ty.fmt(fmt)?;
            }

            write!(fmt, ">")?;
        }

        Ok(())
    }
}

impl<S: ToString> From<S> for Type {
    fn from(src: S) -> Self {
        Type {
            name: src.to_string(),
            generics: vec![],
        }
    }
}

impl<'a> From<&'a Type> for Type {
    fn from(src: &'a Type) -> Self {
        src.clone()
    }
}
