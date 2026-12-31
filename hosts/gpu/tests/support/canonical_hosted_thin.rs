use super::{artifacts, execute, limits, runtime};
use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    JitProgramArtifact, NativeCompileError, NativeCompileLimits,
    emit_thin_program_object_with_limits,
};

fn thin_imports(
    object: &mech_gpu::native_artifact::ThinProgramObject,
) -> std::collections::BTreeSet<&str> {
    use cranelift_object::object::{File, Object, ObjectSymbol};
    let file = File::parse(object.object.as_slice()).unwrap();
    file.symbols()
        .filter(|symbol| symbol.is_undefined())
        .filter_map(|symbol| symbol.name().ok())
        .map(|name| name.trim_start_matches('_'))
        .filter(|name| name.starts_with("mech_thin_"))
        .collect()
}

// The selector operations below consume the generic table sort. Check the
// object independently of the reported arena size. Each publication on the
// ordinary path appends one immutable handle. On an index hit a zeroed
// buffer replaces the unique result, without an extra publication.
fn assert_inventory_layout(
    object: &mech_gpu::native_artifact::ThinProgramObject,
    selection: &[&str],
    lines: usize,
) {
    let imports = thin_imports(object);
    let common = [
        "stdin_text",
        "present_u64",
        "unique_u64",
        "zeroed", // The counts vector.
        "table_u64",
        "sort_indices",
    ];
    for &helper in common.iter().chain(selection).chain(&["at", "stdout_word"]) {
        assert!(
            imports.contains(format!("mech_thin_{helper}").as_str()),
            "missing thin helper {helper} in {imports:?}"
        );
    }
    assert!(!imports.contains("mech_thin_ranked_histogram"));
    assert!(!imports.contains("mech_thin_decimal_histogram"));
    assert!(object.byte_entry.is_none() && !object.direct_line);
    assert_eq!(object.value_slots, common.len() + selection.len());
    assert_eq!(object.output_lines, lines);
}

const INVENTORY: &str = "\
+> sequence
+> table
+> text
+> @stream := cli/stdin
+> @out := cli/stdout
parsed<[u64?]> := text/lines(@stream/text)
items := [value | value<u64> <- parsed]
distinct<{u64}> := items
labels<[u64]> := distinct
frequencies := [sequence/length([item | item <- items, item == label]) | label <- labels]
records := | label<u64> frequency<u64> | labels frequencies |
positions := records_sort-indices([(.frequency, :asc), (.label, :desc)])
selected := labels[positions[1..=2]]
product := selected[1] * selected[2] + 7u64
@out/line <- product<string>
";

#[test]
fn standalone_accepts_typed_count_sort_and_checked_arithmetic_on_original_and_decoded_artifacts() {
    for source in [
        INVENTORY.to_owned(),
        INVENTORY.replace(
            "labels<[u64]> := distinct",
            "labels := [item | item <- distinct]",
        ),
    ] {
        let (variants, catalog) = artifacts(&source);
        for artifact in variants {
            let object = emit_thin_program_object_with_limits(
                &artifact,
                &catalog,
                NativeCompileLimits::default(),
            )
            .unwrap();
            assert!(!object.object.is_empty());
            // positions[range], then labels[selected positions].
            assert_inventory_layout(&object, &["range", "gather", "gather"], 1);
            let limit = NativeCompileLimits {
                max_code_bytes: 0,
                ..Default::default()
            };
            assert!(matches!(
                emit_thin_program_object_with_limits(&artifact, &catalog, limit),
                Err(NativeCompileError::Limit {
                    dimension: "code bytes",
                    ..
                })
            ));
        }
    }
}

#[test]
fn standalone_sizes_its_slots_from_the_emitted_program() {
    let echo = "+> @in := cli/stdin\n+> @out := cli/stdout\n@out/line <- @in/text\n";
    let (variants, catalog) = artifacts(echo);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert_eq!((object.value_slots, object.output_lines), (1, 1));
    }
}

#[test]
fn standalone_emits_refined_integer_membership() {
    let source = r#"+> @input := cli/stdin
+> @output := cli/stdout

⟨display⟩ := ⟨u64:0..=9999⟩
text := @input/text
n := text_length
inside := n ∈ ⟨display⟩
outside := n ∉ ⟨display⟩
message := (inside, outside)?
  | (true, false) => "inside"
  | (false, true) => "outside"
  | * => "disagree".
@output/line <- message
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 1);
    }
}

#[test]
fn native_collects_rows_of_enums_with_payloads() {
    let source = r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

<entry> := :data<(string,string)> | :skip
entry-for(label<string>) => entry<entry> :=
  entry := label? | "skip" => :skip | * => :data((label, "r")).
matches(entry<entry>) => found<bool> :=
  found := entry? | :data((left, right)) => left == right | :skip => false.
entries := [entry-for(label) | label <- lines(@input/text)]
count := [1 | entry <- entries, matches(entry)]_length
@output/line <- count<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 1);
    }

    let (variants, catalog) = artifacts(&source.replace("@output/line", "@output/text"));
    for artifact in variants {
        let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let memory = ManagedMemoryBudget::new(16 * 1024 * 1024);
        for (input, expected) in [(b"skip\nb\nr\nr\n".as_slice(), "2"), (b"", "0")] {
            let (mut runtime, trace) = runtime(input, true);
            execute(&mut runtime, &artifact, &jit, limits(), &memory).unwrap();
            assert_eq!(trace.lock().unwrap().output, expected);
            assert_eq!(memory.used_bytes(), 0);
            runtime.shutdown().unwrap();
        }
    }
}

#[test]
fn native_matches_optional_string_pairs_and_checks_decimal_parsing_with_recursive_sets() {
    let split = r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

parts := split-once(@input/text, "→")
message := parts?
  | pair<(string,string)> => pair.1 + "|" + pair.2
  | _ => "missing".
@output/line <- message
"#;
    let sets = r#"+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

descend(seen<{u64}>, n<u64>) => total<u64> :=
  next := {i | i <- n..=n}
  all := seen ∪ next
  total := (n == 0)?
    | true => all_size
    | false => descend(all, n - 1).

seed<{u64}> := {}
numbers := [word | word<u64> <- [parse-u64(@input/text)]]
n := numbers[1]
answer := descend(seed, n)
@output/line <- answer<string>
"#;
    let split_cases: &[(&[u8], &str)] = &[("é→b→c".as_bytes(), "é|b→c"),
        ("→β".as_bytes(), "|β"), (b"missing", "missing")];
    let set_cases: &[(&[u8], &str)] = &[(b"0", "1"), (b"4", "5"), (b"17", "18")];
    for (source, cases) in [(split, split_cases), (sets, set_cases)] {
        let (variants, catalog) = artifacts(source);
        for artifact in variants {
            let object = emit_thin_program_object_with_limits(
                &artifact, &catalog, NativeCompileLimits::default(),
            ).unwrap();
            assert_eq!(object.output_lines, 1);
        }
        let (variants, catalog) = artifacts(&source.replace("@output/line", "@output/text"));
        for artifact in variants {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let memory = ManagedMemoryBudget::new(16 * 1024 * 1024);
            for &(input, expected) in cases {
                let (mut host, trace) = runtime(input, true);
                execute(&mut host, &artifact, &jit, limits(), &memory).unwrap();
                assert_eq!(trace.lock().unwrap().output, expected);
                assert_eq!(memory.used_bytes(), 0);
                host.shutdown().unwrap();
            }
            if source == sets {
                // Absence cannot silently turn into a valid recursion depth.
                let (mut host, trace) = runtime(b"bad", true);
                assert!(matches!(
                    execute(&mut host, &artifact, &jit, limits(), &memory),
                    Err(
                        mech_runtime::CanonicalNativeResourceRunError::BeforeCommit {
                            phase: "native execution",
                            ..
                        }
                    )
                ));
                assert_eq!(trace.lock().unwrap().deliveries, 0);
                assert_eq!(memory.used_bytes(), 0);
                host.shutdown().unwrap();
            }
        }
    }
}

#[test]
fn standalone_requires_proven_equality_reduction_and_its_declared_output_capability() {
    for source in [
        INVENTORY.replace("item == label", "item != label"),
        INVENTORY.replace("@out/line <-", "@out/text <-"),
        format!("{INVENTORY}@out/text <- product<string>\n"),
    ] {
        let (variants, catalog) = artifacts(&source);
        for artifact in variants {
            assert!(matches!(
                emit_thin_program_object_with_limits(
                    &artifact,
                    &catalog,
                    NativeCompileLimits::default()
                ),
                Err(NativeCompileError::Backend(_))
            ));
        }
    }
}

#[test]
fn standalone_emits_dynamic_ranges_and_each_ordered_stdout_line() {
    let source = INVENTORY[..INVENTORY.find("selected :=").unwrap()].to_owned()
        + "ranked := labels[positions]\n"
        + "last := sequence/length(ranked)\n"
        + "first-pair := ranked[1..=2]\n"
        + "last-pair := ranked[(last - 1u64)..=last]\n"
        + "first-product := first-pair[1] * first-pair[2]\n"
        + "last-product := last-pair[1] * last-pair[2]\n"
        + "@out/line <- first-product<string>\n"
        + "@out/line <- last-product<string>\n";
    let (variants, catalog) = artifacts(&source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        // Gather the ranked column, then select each pair independently.
        assert_inventory_layout(
            &object,
            &["gather", "range", "gather", "range", "gather"],
            2,
        );
    }
}

#[test]
fn standalone_emits_relative_selectors_and_reserves_both_effects() {
    let prefix = &INVENTORY[..INVENTORY.find("selected :=").unwrap()];
    for selector in ["-1..=-2", "2..=-1"] {
        let source = format!(
            "{prefix}ranked := labels[positions]\npair := ranked[{selector}]\nfirst := pair[1]\nlast := ranked[-1]\n@out/line <- first<string>\n@out/line <- last<string>\n"
        );
        let (variants, catalog) = artifacts(&source);
        for artifact in variants {
            let object = emit_thin_program_object_with_limits(
                &artifact,
                &catalog,
                NativeCompileLimits::default(),
            )
            .unwrap();
            assert_eq!(object.output_lines, 2);
        }
    }
}

#[test]
fn standalone_preserves_flat_length_through_an_open_matrix_state() {
    let source = r#"+> @input := cli/stdin
+> @output := cli/stdout
#Length(values<[u64]>) => <u64>
  | :Read(values<[u64]>)
  | :Done(answer<u64>).
#Length(values) -> :Read(values)
  :Read(values) -> :Done(values_length)
  :Done(answer) => answer.
values<[u64]> := [1 | character <- @input/text]
answer := #Length(values)
@output/line <- answer<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 1);
    }
}

#[test]
fn standalone_emits_fixed_word_rows_and_columns() {
    let source = r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

#Length(values<[u64]>) => <u64>
  | :Read(values<[u64]>)
  | :Done(answer<u64>).
#Length(values) -> :Read(values)
  :Read(values) -> :Done(values_length)
  :Done(answer) => answer.

input := @input/text
n := input_length
values := [n (n + 7u64)]
columns := [n; (n + 8u64)]
row-size := #Length(values)
column-size := #Length(columns)
row-total := sum(values)
column-total := sum(columns)
@output/line <- row-size<string>
@output/line <- row-total<string>
@output/line <- column-size<string>
@output/line <- column-total<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 4);
    }
}

#[test]
fn standalone_widens_and_sums_an_open_matrix_state() {
    let source = r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

total(values<[u64]>) => answer<u128> :=
  wide<[u128]> := values
  answer := sum(wide).

#Total(values<[u64]>) => <u128>
  | :Read(values<[u64]>)
  | :Done(answer<u128>).

#Total(values) -> :Read(values)
  :Read(values) -> :Done(total(values))
  :Done(answer) => answer.

values := [18446744073709551615u64 | character <- @input/text]
answer := #Total(values)
@output/line <- answer<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 1);
    }
}

#[test]
fn standalone_compiles_scalar_recursion_with_operations_after_the_call() {
    let source = r#"+> @input := cli/stdin
+> @output := cli/stdout
octal-digits(value<u64>) => digits<u64> :=
  digits := (value < 8)? | true => value | false => octal-digits(value / 8) * 10 + value % 8.
input := @input/text
value := octal-digits(input_length)
@output/line <- value<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 1);
    }
}

#[test]
fn standalone_emits_word_set_algebra_and_sequence_conversion() {
    let source = r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout
input := @input/text
n := input_length
indices := 1..=(n + 1)
odd<{u64}> := [i | i <- indices, i <= n, i % 2 == 1]
prefix<{u64}> := [i | i <- indices, i <= n, i <= 2]
merged := odd ∪ prefix
values<[u64]> := merged ∖ prefix
answer := sum(values)
@output/line <- answer<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 1);
    }
}

#[test]
fn standalone_transports_word_carriers_between_visits() {
    let source = r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

#Rotate(turns<u64>) => <u64>
  | :Seed
  | :Visit(left<[u64]>, right<[u64]>, count<u64>)
  | :Finish(total<u64>).

#Rotate(turns) -> :Seed
  :Seed -> :Visit([0u64], [7u64], 0)
  :Visit(left, right, count)
    | count == turns -> :Finish(100 * sum(left) + sum(right))
    | * -> :Visit([x + count + 1 | x <- right], left, count + 1)
  :Finish(total) => total.

input := @input/text
answer := #Rotate(input_length)
@output/line <- answer<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 1);
    }
}

#[test]
fn standalone_formats_and_retains_text_in_tail_calls() {
    let sources = [
        r#"+> @input := cli/stdin
+> @output := cli/stdout

replace-all(digits<string>, from<string>, to<string>, pos<u64>, output<string>) => replaced<string> :=
    last := pos + from_length - 1
    matches := (last <= digits_length)?
      | true => digits[pos..=last] == from
      | false => false.
    replaced := (pos <= digits_length, matches)?
      | (false, *) => output
      | (true, true) => replace-all(digits, from, to, last + 1, output + to)
      | (true, false) => replace-all(digits, from, to, pos + 1, output + digits[pos]).


input := @input/text
replacement := replace-all(input, "a", "bc", 1, "")
@output/line <- replacement
"#,
        r#"+> @input := cli/stdin
+> @output := cli/stdout

digits(value<u64>) => size<u64> :=
  display := value<string>
  size := display_length.

#Count(last<u64>) => <u64>
  | :Add(value<u64>, total<u64>).

#Count(last) -> :Add(last, 0)
  :Add(value, total)
    | value == 0 => total
    | * -> :Add(value - 1, total + digits(value)).

input := @input/text
answer := #Count(input_length)
@output/line <- answer<string>
"#,
    ];
    for source in sources {
        let (variants, catalog) = artifacts(source);
        for artifact in variants {
            let object = emit_thin_program_object_with_limits(
                &artifact,
                &catalog,
                NativeCompileLimits::default(),
            )
            .unwrap();
            assert!(!object.object.is_empty());
            assert_eq!(object.output_lines, 1);
        }
    }
}

#[test]
fn standalone_emits_standard_text_transformations() {
    let source = r#"+> text/*
+> number/format-radix
+> @input := cli/stdin
+> @output := cli/stdout
words := split(@input/text)
count := words_length
value := format-radix(count, 16)
result := replace(value, "a", "A")
@output/line <- result
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 1);
    }
}


#[test]
fn standalone_emits_resizable_recursive_word_sequences_and_direct_sets() {
    let source = r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

grow(values<[u64]>, goal<u64>) => size<u64> :=
  size := (values_length >= goal)?
    | true => values_length
    | * => grow([i | i <- 1..=(values_length + 1)], goal).

text := @input/text
start<[u64]> := [0]
size := grow(start, text_length)
keys := {i % 3 | i <- 1..=size}
values<[u64]> := keys
answer := sum(values)
@output/line <- answer<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert!(!object.object.is_empty());
        assert_eq!(object.output_lines, 1);
    }
}

#[test]
fn standalone_emits_nested_indexed_updates_and_copies_observable_aliases() {
    let nested = r#"+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

<workspace> := <[u64]:1,4>
inner(row<workspace>, at<u64>) => result<workspace> :=
  ~next := row
  next[at] = row[at] + 1u64
  result := (at < 4)?
    | true => inner(next, at + 1u64)
    | false => next.

outer(row<workspace>, turns<u64>) => result<u64> :=
  next := inner(row, 1u64)
  result := (turns > 0)?
    | true => outer(next, turns - 1u64)
    | false => next[1u64] + next[4u64].

seed<workspace> := [0u64 2u64 0u64 3u64]
numbers := [word | word<u64> <- [parse-u64(@input/text)]]
answer := outer(seed, numbers[1])
@output/line <- answer<string>
"#;
    let aliased = r#"+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

<workspace> := <[u64]:1,8>
walk(row<workspace>, i<u64>, n<u64>) => answer<u64> :=
  a := row[1u64]
  b := row[2u64]
  ~next := row
  next[1u64] = a + 1
  next[2u64] = b + a
  old := row[1u64]
  answer := (i < n)?
    | true => walk(next, i + 1, n)
    | false => old + b.

seed<workspace> := [0u64 0u64 0u64 0u64 0u64 0u64 0u64 0u64]
numbers := [word | word<u64> <- [parse-u64(@input/text)]]
n := numbers[1]
answer := walk(seed, 0, n)
@output/line <- answer<string>
"#;
    for source in [nested, aliased] {
        let (variants, catalog) = artifacts(source);
        for artifact in variants {
            let object = emit_thin_program_object_with_limits(
                &artifact,
                &catalog,
                NativeCompileLimits::default(),
            ).unwrap();
            assert!(!object.object.is_empty());
            assert_eq!(object.output_lines, 1);
        }
    }
}

#[test]
fn standalone_emits_input_sized_indexed_updates_and_read_only_walks() {
    let source = r#"+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

<row> := <[u64]>
fill(row<row>, i<u64>, end<u64>) => result<row> :=
  ~next := row
  next[i] = i * 2
  result := (i < end)?
    | true => fill(next, i + 1, end)
    | * => next.

sum-from(row<row>, i<u64>, end<u64>, sum<u64>) => result<u64> :=
  result := (i <= end)?
    | true => sum-from(row, i + 1, end, sum + row[i])
    | * => sum.

numbers := [word | word<u64> <- [parse-u64(@input/text)]]
n := numbers[1]
start<row> := [0u64 | i <- 1u64..=n]
filled := fill(start, 1, n)
answer := sum-from(filled, 1, n, 0)
@output/line <- answer<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact, &catalog, NativeCompileLimits::default(),
        ).unwrap();
        assert_eq!(object.output_lines, 1);
    }
}

#[test]
fn standalone_emits_ascii_grapheme_rows_set_membership_and_signed_text() {
    let source = r#"+> @input := cli/stdin
+> @output := cli/stdout

map := {"a": 0u64, "b": 255u64, "\r\n": 7u64}
letters := [map{symbol} | symbol <- @input/text]
last := (letters_length > 0)? | true => letters[-1] | * => 0u64.
last-key := letters_length + 8
keys := {n | n <- 1u64..=last-key, n != letters_length}
score := (last ∈ keys)? | true => -1i64 | * => (-9223372036854775807i64 - 1i64).
@output/line <- score<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact, &catalog, NativeCompileLimits::default(),
        ).unwrap();
        assert_eq!(object.output_lines, 1);
    }
}


#[test]
fn standalone_unwraps_and_destructures_tuple_rows_in_generators() {
    let source = r#"+> text/*
+> number/parse-u64
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

parts := [pair | line <- lines(@input/text), pair<(string,string)> <- [split-once(line, "-")]]
links := [(a, b) | (left, right) <- parts, a<u64> <- [parse-u64(left)], b<u64> <- [parse-u64(right)]]
labels := {b | (a, b) <- links, a != b}
answer := sum(labels<[u64]>)
@output/line <- answer<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact, &catalog, NativeCompileLimits::default(),
        ).unwrap();
        assert_eq!(object.output_lines, 1);
    }
}

#[test]
fn standalone_reuses_pair_projection_sets_and_private_membership() {
    let source = r#"+> number/parse-u64
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

numbers := [word | word<u64> <- [parse-u64(@input/text)]]
n := numbers[1]
pairs := [(key, key + 1u64) | key <- 1u64..=n]

peers(pairs<[(u64,u64)]:1,*>, key<u64>) => found<{u64}> :=
  found := {b | (a, b) <- pairs, a == key} ∪ {a | (a, b) <- pairs, b == key}.

spread(pairs<[(u64,u64)]:1,*>, frontier<{u64}>, seen<{u64}>) => result<u64> :=
  nearby := {next | value <- frontier, adjacent := peers(pairs, value), next <- adjacent}
  remainder := nearby ∖ seen
  expanded := seen ∪ remainder
  result := (remainder_size == 0)?
    | true => sum(frontier<[u64]>)
    | * => spread(pairs, remainder, expanded).

start := {key | key <- 1u64..=n, key == 1}
answer := spread(pairs, start, start)
@output/line <- answer<string>
"#;
    // A fresh relation on the next visit cannot reuse the seed index.
    let changed = source.replace(
        "spread(pairs, remainder, expanded)",
        "spread([(a, b + 1u64) | (a, b) <- pairs], remainder, expanded)",
    );
    for (program, unchanged) in [(source, true), (changed.as_str(), false)] {
        let (variants, catalog) = artifacts(program);
        for artifact in variants {
            let object = emit_thin_program_object_with_limits(
                &artifact,
                &catalog,
                NativeCompileLimits::default(),
            )
            .unwrap();
            let imports = thin_imports(&object);
            assert_eq!(
                imports.contains("mech_thin_flow_expand_pair_frontier"),
                unchanged,
                "{imports:?}"
            );
            assert!(imports.contains("mech_thin_flow_seed_membership"));
        }
    }
}

#[test]
fn standalone_fuses_split_rows_with_numeric_pair_and_label_consumers() {
    let source = r#"+> text/*
+> number/parse-u64
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

rows := [pair | line <- lines(@input/text), pair<(string,string)> <- [split-once(line, "=")]]
pairs := [(a, b) | (left, right) <- rows, a<u64> <- [parse-u64(left)], word <- split(replace(right, ";", " ")), b<u64> <- [parse-u64(word)]]
origins := {n | (left, right) <- rows, n<u64> <- [parse-u64(left)]}
targets := {b | (a, b) <- pairs}
labels := origins ∪ targets
answer := sum(labels<[u64]>)
@output/line <- answer<string>
"#;
    let (variants, catalog) = artifacts(source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact, &catalog, NativeCompileLimits::default(),
        ).unwrap();
        assert!(thin_imports(&object).contains("mech_thin_flow_parse_flat_pairs"));
    }
}

#[test]
fn standalone_builds_delimited_pair_indexes_and_filters_their_counts() {
    let source = r#"+> text/*
+> number/parse-u64
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

rows := [pair | line <- lines(@input/text), pair<(string,string)> <- [split-once(line, "=")]]
pairs := [(a, b) | (left, right) <- rows, a<u64> <- [parse-u64(left)], word <- split(replace(right, ";", " ")), b<u64> <- [parse-u64(word)]]

peers(pairs<[(u64,u64)]:1,*>, key<u64>) => found<{u64}> :=
  found := {b | (a, b) <- pairs, a == key} ∪ {a | (a, b) <- pairs, b == key}.

labels := {n | (left, right) <- rows, n<u64> <- [parse-u64(left)]} ∪ {b | (a, b) <- pairs}
leaves := {key | key <- labels, adjacent := peers(pairs, key), adjacent_size < 2}
answer := sum(leaves<[u64]>)
@output/line <- answer<string>
"#;
    // The packed index is private to the count filter. A separate
    // projection requires the ordinary index and must keep its neighbors.
    let observed = source.replace(
        "answer := sum(leaves<[u64]>)",
        "degrees := [adjacent_size | key <- labels, adjacent := peers(pairs, key)]\nanswer := sum(leaves<[u64]>) + sum(degrees)",
    );
    for (program, packed) in [(source, true), (observed.as_str(), false)] {
        let (variants, catalog) = artifacts(program);
        for artifact in variants {
            let object = emit_thin_program_object_with_limits(
                &artifact,
                &catalog,
                NativeCompileLimits::default(),
            )
            .unwrap();
            let imports = thin_imports(&object);
            assert_eq!(
                imports.contains("mech_thin_flow_parse_packed_pairs"),
                packed,
                "{imports:?}"
            );
            assert_eq!(
                imports.contains("mech_thin_flow_parse_indexed_pairs"),
                !packed,
                "{imports:?}"
            );
            assert!(imports.contains("mech_thin_flow_filter_pair_counts"));
        }
    }
}
