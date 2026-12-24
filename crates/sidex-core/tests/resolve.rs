//! Tests for the resolution of imports and types.

use sidex_core::ir;

/// Paths can refer to definitions in any order, in other schemas, and in the standard
/// library.
#[test]
fn valid_paths() {
    let main = "import ::core::builtins::uuid
        import other
        import other::*
        record A { id: uuid, later: B, qualified: other::C, unqualified: C }
        record B {}";
    let (_, report) = sidex_testing::compile_schemas(&[("main", main), ("other", "record C {}")]);
    assert_eq!(sidex_testing::messages(&report), [""; 0]);
}

/// Imports of anything that does not exist are errors.
#[test]
fn unresolved_imports() {
    assert_error(
        "import nothing::Thing",
        "Bundle `demo` has no schema `nothing`.",
    );
    assert_error("import ::nothing::Thing", "Unknown bundle `nothing`.");
    assert_error(
        "import ::core::builtins::{uuid, nope}",
        "Schema `builtins` has no definition `nope`.",
    );
    assert_error(
        "import ::core::builtins::uuid::*",
        "Definitions have no members to import with `*`.",
    );
}

/// The meaning of a name does not depend on the order of the imports.
#[test]
fn imports_of_the_same_name() {
    let compile = |imports: &str, field: &str| {
        let main = format!("{imports} record Main {{ x: {field} }}");
        let foo = "record Foo {}";
        let schemas = [("main", main.as_str()), ("a", foo), ("b", foo)];
        let (compiled, report) = sidex_testing::compile_schemas(&schemas);
        let ir::DefKind::RecordType(record) = &compiled.def("Main").kind else {
            unreachable!("`Main` is a record");
        };
        let def = compiled.ir.type_def(&record.fields[0].typ).unwrap();
        let schema = compiled.ir[def.schema].name.clone();
        let messages = sidex_testing::messages(&report);
        (schema, messages.join(" "))
    };
    // Explicit imports have precedence, and wildcards may overlap in other names.
    for imports in ["import a::* import b::Foo", "import b::Foo import a::*"] {
        assert_eq!(compile(imports, "Foo"), ("b".to_owned(), String::new()));
    }
    let wildcards = "import a::* import b::* import b";
    assert_eq!(
        compile(wildcards, "b::Foo"),
        ("b".to_owned(), String::new())
    );
    assert_eq!(
        compile(wildcards, "Foo").1,
        "Several imports with `*` contain `Foo`."
    );
    assert_eq!(
        compile("import a::Foo import b::Foo", "u8").1,
        "Different imports have the name `Foo`."
    );
    assert_eq!(compile("import a::Foo import a::Foo", "Foo").1, "");
}

/// Types that do not exist or are not types are errors.
#[test]
fn unresolved_types() {
    assert_error(
        "record A { x: Missing }",
        "Cannot find `Missing` in this schema.",
    );
    assert_error(
        "record A { x: [Missing] }",
        "Cannot find `Missing` in this schema.",
    );
    assert_error(
        "import ::core::builtins record A { x: builtins }",
        "`builtins` is a schema, not a type.",
    );
}

/// Names must be unique where they are defined.
#[test]
fn duplicate_names() {
    assert_error(
        "record A {} alias A: string",
        "Definition `A` is defined more than once.",
    );
    assert_error(
        "record A { x: string, y: u8, x: u8 }",
        "Field `x` is defined more than once.",
    );
    assert_error(
        "variant A { B, B: string }",
        "Case `B` is defined more than once.",
    );
    assert_error(
        "record A<T, T> { x: T }",
        "Type variable `T` is defined more than once.",
    );
}

/// Types need one argument for each type variable of their definition.
#[test]
fn wrong_number_of_type_arguments() {
    assert_error(
        "alias A: Map<string>",
        "`Map` takes 2 type arguments, but there are 1.",
    );
    assert_error(
        "alias A: string<u8>",
        "`string` takes 0 type arguments, but there are 1.",
    );
    assert_error(
        "record A { x: Sequence }",
        "`Sequence` takes 1 type argument, but there are 0.",
    );
    assert_error(
        "record A<T> { x: T<u8> }",
        "`T` takes 0 type arguments, but there are 1.",
    );
}

/// Aliases and wrappers that never end are errors, but other recursive types are not.
#[test]
fn cyclic_definitions() {
    for text in [
        "alias A: A",
        "alias A: [A]",
        "alias A: [string: A] record R { a: A }",
        "alias Id<T>: T alias A: Id<A>",
        "alias A<T>: A<[T]>",
        "record R<T> { x: T } alias A: R<A>",
    ] {
        assert_error(text, "Alias `A` contains itself.");
    }
    for text in [
        "wrapper W: W record R { w: W }",
        "wrapper Id<T>: T wrapper W: Id<W>",
        "alias Id<T>: T wrapper W: Id<W> variant V { Case: W }",
        "wrapper W<T>: W<[T]>",
    ] {
        assert_error(text, "Wrapper `W` contains itself.");
    }
    let (_, report) = sidex_testing::compile_text("alias A: B alias B: A alias C: A");
    assert_eq!(
        sidex_testing::messages(&report),
        ["Alias `A` contains itself.", "Alias `B` contains itself."]
    );

    let text = "wrapper List<T>: [T]
        wrapper Tree: List<Tree>
        alias Id<T>: T
        alias Twice: Id<Id<Node>>
        record Node { next?: Twice, tree: Tree }";
    let (_, report) = sidex_testing::compile_text(text);
    assert_eq!(sidex_testing::messages(&report), [""; 0]);
}

/// Generic types must have finitely many instances.
#[test]
fn growing_instances() {
    let message = "Generic type `A` mentions ever larger instances of itself.";
    for text in [
        "record A<T> { next?: A<[T]> }",
        "record A<T> { next?: B<[T]> } record B<T> { next?: A<T> }",
        "record A<T, U> { next?: A<U, [T]> }",
        "record A<T> { next: [A<Box<T>>] } record Box<T> { value: T }",
        "record A<T> { next?: A<Id<Seq<T>>> } alias Id<T>: T alias Seq<T>: [T]",
    ] {
        assert_error(text, message);
    }
    for text in [
        "record A<T> { next?: A<T>, items: [T] }",
        "record A<T> { next?: A<[string]>, value: T }",
        "record A<T, U> { next?: A<U, T>, value: T }",
        "record A<T> { next?: B<[T]> } record B<T> { value: T }",
        "record A<T> { next?: A<Id<T>>, value: T } alias Id<T>: T",
    ] {
        let (_, report) = sidex_testing::compile_text(text);
        assert_eq!(
            sidex_testing::messages(&report),
            Vec::<&str>::new(),
            "{text}"
        );
    }
}

/// Type parameters must have an effect on their definition.
#[test]
fn unused_type_params() {
    let message = "The type parameter `T` of `A` is unused.";
    for text in [
        "record A<T> { a: u8 }",
        "wrapper A<T>: string",
        "alias A<T>: string",
        "record A<T> { next?: A<T> }",
        "record A<T> { b?: B<T> } record B<U> { a?: A<U>, value: C<U, U> } record C<V, W> { a: [V], b: W }",
    ] {
        let (_, report) = sidex_testing::compile_text(text);
        let is_unused = sidex_testing::messages(&report) == [message];
        assert_eq!(is_unused, !text.contains("C<"), "{text}");
    }
    for text in ["opaque A<T>", "record A<T> { a: [string: T] }"] {
        let (_, report) = sidex_testing::compile_text(text);
        assert_eq!(sidex_testing::messages(&report), [""; 0], "{text}");
    }
}

/// The manifest must declare the groups that definitions belong to.
#[test]
fn undeclared_groups() {
    assert_error(
        r#"#[group(name = "device")] record A {}"#,
        "Group `device` is not declared in the manifest of bundle `demo`.",
    );
}

#[track_caller]
fn assert_error(text: &str, message: &str) {
    let (_, report) = sidex_testing::compile_text(text);
    assert_eq!(sidex_testing::messages(&report), [message], "{text}");
}
