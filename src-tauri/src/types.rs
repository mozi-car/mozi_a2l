use std::collections::BTreeMap;

// ── ELF symbol extraction types ──────────────────────────────────────────────

/// Symbol type classification for ELF symbols.
#[derive(Debug, Clone, PartialEq)]
pub enum SymbolType {
    /// Object (variable/array)
    Object,
    /// Function
    Func,
    /// Section symbol
    Section,
    /// File name
    File,
    /// Other/unknown
    Unknown,
}

/// Read/Write/Execute permissions for a memory region.
#[derive(Debug, Clone, PartialEq)]
pub enum RwPermission {
    Read,
    Write,
    ReadWrite,
    Execute,
    Unknown,
}

/// Information about a single extracted ELF symbol.
#[derive(Debug, Clone)]
pub struct SymbolInfo {
    /// Symbol name (demangled if C++).
    pub name: String,
    /// Virtual address of the symbol.
    pub address: u64,
    /// Size in bytes.
    pub size: u64,
    /// Symbol type (function, object, etc.).
    pub sym_type: SymbolType,
    /// Section name the symbol belongs to (e.g., ".data", ".bss").
    pub section: String,
    /// Memory permissions for the symbol's region.
    pub rw_permission: RwPermission,
    /// DWARF type name if available (e.g., "float", "uint32_t").
    pub dwarf_type: Option<String>,
}

/// Legacy alias used by the writer module.
pub type Symbol = SymbolInfo;

// ── A2L value type ───────────────────────────────────────────────────────────

/// The fundamental value type in the A2L system.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    List(Vec<Value>),
    Map(BTreeMap<String, Value>),
}

impl Value {
    /// Returns a human-readable type name for this value.
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Bool(_) => "bool",
            Value::Int(_) => "int",
            Value::Float(_) => "float",
            Value::String(_) => "string",
            Value::List(_) => "list",
            Value::Map(_) => "map",
        }
    }

    /// Truthiness: `nil` and `false` are falsy, everything else is truthy.
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Nil => false,
            Value::Bool(b) => *b,
            _ => true,
        }
    }
}

/// Shared ownership smart pointer used throughout the system.
pub type Shared<T> = std::rc::Rc<T>;

/// A shared, mutable environment for variable bindings.
pub type Env = Shared<std::cell::RefCell<Environment>>;

/// The environment stores variable bindings in a chain of scopes.
#[derive(Debug, Clone)]
pub struct Environment {
    pub bindings: BTreeMap<String, Value>,
    pub parent: Option<Env>,
}

impl Environment {
    /// Create a new root environment with no parent.
    pub fn new() -> Self {
        Environment {
            bindings: BTreeMap::new(),
            parent: None,
        }
    }

    /// Create a new child environment with the given parent.
    pub fn with_parent(parent: Env) -> Self {
        Environment {
            bindings: BTreeMap::new(),
            parent: Some(parent),
        }
    }

    /// Look up a variable name, walking up the parent chain.
    pub fn get(&self, name: &str) -> Option<Value> {
        if let Some(v) = self.bindings.get(name) {
            return Some(v.clone());
        }
        if let Some(ref parent) = self.parent {
            return parent.borrow().get(name);
        }
        None
    }

    /// Define or update a binding in the current (local) scope.
    pub fn set(&mut self, name: String, value: Value) {
        self.bindings.insert(name, value);
    }

    /// Assign to an existing binding, walking up the parent chain.
    /// Returns `true` if the binding was found and updated.
    pub fn assign(&mut self, name: &str, value: Value) -> bool {
        if self.bindings.contains_key(name) {
            self.bindings.insert(name.to_string(), value);
            return true;
        }
        if let Some(ref parent) = self.parent {
            return parent.borrow_mut().assign(name, value);
        }
        false
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}
