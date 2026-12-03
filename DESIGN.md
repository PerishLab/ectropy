# Design

Ectropy is an errors-only structural checker. It owns a grammar-first parser
substrate and presents one language-independent structure tree to laws. It does
not compile target languages, depend on their toolchains for semantic
validation, or claim repository and release policy that belongs to Plumb.

## Constitution

Executable terrain outweighs prose around it. A mechanically detectable signal
belongs under a named law, and a clean result is valid only when all admitted
terrain was understood. Every finding is therefore an error. Judgment that
cannot honestly justify a refusal remains outside the checker.

KISS refuses anonymous models. A short expression is not simple while it hides
a combination space, table, object, parameter structure, state transition, or
translation. KISS stands above the individual laws and is never itself a
finding or suppression label.

A word is one vocabulary atom in its language namespace, not necessarily one
English word. Single-word pressure points downward to namespace rules and
upward to the product vocabulary. Paths below a module root are names on the
same terms, so fusing a compound directory into a compound file cannot evade
the law. `word` admits no boundary exemption, toggle, or allowlist. The root
domain vocabulary is checked by the regular scan.

Single-word follows name ownership rather than spelling alone. Identifiers
declared by the repository — its own declarations and explicit local aliases
(such as `use a::b as foo_bar`) — are subject to `word`. Import-like
bindings that adopt or fulfill names owned outside that binding site (an
external namespace or a declared trait contract: `use`/`import` paths without a
rename, Rust trait `impl ... for ...` direct member signatures, Rust `extern`
FFI foreign declarations, and analogous external contract surfaces) lie
naturally outside `word` evidence rather than receiving ad-hoc exemptions. Code
inside those surfaces that declares new repository-owned names — such as local
`let` bindings and nested declarations inside a trait `impl` method body —
remains repository-owned and stays checked by `word`.

### Built-in word lexicon

The kernel indexes 9,314 sorted atoms decoded from the four front-coded
lexicon shards at [Simplex `b48295a`](https://github.com/PerishLab/simplex/tree/b48295a814fa27d20927d23af092b7f3432343ed/lemmas/compiler/front/words/shards).
Each chunk starts with an empty previous word. Each prefix byte gives the
number of bytes to keep from that word as `byte - '0'`, followed by the new
lowercase suffix. The built-in lookup includes Simplex's suffix rules and a
small supplement for protocol tokens, language names, and technical vocabulary
such as `json`, `websocket`, `typescript`, `markdown`, and `config`. Conventional
headwords missing from the shards, such as `finding` and `threshold`, keep
their lexical identity. The beta audit found other examples such as
`delivery`, `knowledge`, and `append`. Closed technical names can have their
own meaning even when their pieces are words, as with Git's `worktree` and the
`GOAWAY` frame. The same atoms apply to owned names and paths and can be pieces
of longer splits. Simplex's additional programming stems, such as `dir`,
`len`, and `idx`, also contribute to splits.
[Beta audit](https://github.com/PerishLab/ectropy/issues/308) ·
[git-worktree](https://git-scm.com/docs/git-worktree) ·
[HTTP/2 GOAWAY](https://www.rfc-editor.org/rfc/rfc9113.html#section-6.8).

After the separator and case checks, a 5 to 32 byte ASCII lowercase spelling
is checked as a complete atom. A recognized atom such as `metadata` passes
even when its spelling can be split. Otherwise `word` fires if any complete
split has at least two atoms of at least two bytes each and at least one atom
of at least three bytes. A reachable split containing a longer atom takes
precedence over a route through two-byte pieces alone. `oncat` qualifies at
five bytes. `incode` qualifies via either `in` + `code` or `inc` + `ode`.
`atongo` has only the two-byte pieces `at` + `on` + `go` and passes. The
lowercase check ends at 32 bytes. Unknown names without a qualifying split
pass the lexical check.

Simplex's `compound.sx`, `fused.sx`, and `joined.sx` corpus cases supply
`filename`, `filepath`, `username`, `toolchain`, and `filldistancesstep`. The
last uses the plural `distances`. Ectropy reports all of them through `word`
on paths or owned declarations. Simplex normalizes spelling before its
lexicon check and separately refuses unknown vocabulary, as illustrated by
the `idx` case in `short.sx` and `tools/harness/limits.sx`. Ectropy uses the
existing separator and case checks for mixed spellings and accepts `idx` as a
standalone name. The word scanner applies the same lexical predicate to path
atoms and owned declarations.

### Word refusal by role

The same built-in matrix drives the scan and `kernel::lexicon::refused(word)`.
The query answers whether the spelling is reserved by any refusal role. Root
vocabulary validation uses it even when that spelling is legitimate in
another role. The scan joins the mask with the roles the grammar projects on
an owned name. A bare TypeScript re-export keeps its existing spelling check.
An explicit export alias supplies an owned name for the role check. A role
finding reports the identifier and the reason at its byte span. A path finding
names the offending atom in the scanned path.

The reference is [Simplex `b48295a`](https://github.com/PerishLab/simplex/tree/b48295a814fa27d20927d23af092b7f3432343ed/lemmas/compiler/front/words),
specifically `masks.sx`, `sense.sx`, `audit.sx`, and the
[vocabulary role corpus](https://github.com/PerishLab/simplex/tree/b48295a814fa27d20927d23af092b7f3432343ed/tools/corpus/vocabulary/role).
The corpus refuses a helper, `Pair`, published `tok` and `op`, a mutating
`valid`, a Boolean `count`, and a raw integer array named `data`. It accepts
a value-returning `data` function. Ectropy uses the same examples and adapts
their evidence to its readers.

| Role | Refusal and domain boundary |
| --- | --- |
| Path and module | Drawer names such as `common`, `types`, and `context`, scratch abbreviations such as `temp`, and prepositions such as `from`. The ordinary `src` path atom remains available for ecosystem layout. Rust projects both inline and file-backed module declarations. |
| Owned declaration | Placeholder and carrier names such as `todo`, `misc`, `helper`, `manager`, `handler`, and `processor` refuse in every owned role. `legacy` is a drawer on paths and types. A configuration variant can still distinguish a legacy source. |
| Nominal and interface | Rust structs, enums, unions, aliases and traits, TypeScript aliases, interfaces and classes, JavaScript classes, and Python classes project their declared kind. `Pair`, `Triple`, and `Quad` refuse on nominals, including aliases, while a Rust enum variant can still name a domain case. `Args` and `Params` refuse as generic carrier names. Pure mutation verbs such as `unlink` refuse on nominals and can name routines. |
| Exposed | Scratch names such as `tok`, `op`, and `idx` refuse on explicit Rust `pub` declarations, public fields, trait members and enum variants, and on direct TypeScript/JavaScript exports, renamed export ports and public class members. Rust restricted visibility keeps scratch names local to that boundary. Python projects no exposure from spelling, importability or `__all__`. |
| Field | `first`, `second`, and `third` obscure the identity of a declared data field in Rust, a TypeScript type or interface property, a TypeScript/JavaScript class property, or an annotated Python class field. An ordinal can still name a routine or a local binding. |
| Flag | A directly spelled Rust `bool`, TS `boolean`, or Python `bool` annotation or routine return gives quantitative or categorical names such as `count`, `mode`, and `state` a flag role. Use a predicate such as `ready`. Keep counts numeric and state in its domain type. |
| Raw array | Rust fixed arrays of `usize` and `u64`, shared `&[usize]`, and mutable references to those fixed arrays or slices project their raw element role. Names such as `data`, `context`, and `state` obscure the element's meaning here. TS/JS numbers and Python containers supply no equivalent raw integer evidence. |
| Mutating command | A Rust function with a direct mutable reference seat or mutable self and an omitted or unit return refuses pure state adjectives such as `valid`. A read-only query or a function returning a value can use that predicate. TS/JS and Python supply no corresponding mutable-reference syntax. |

`State`, `Input`, `Output`, and `Progress` remain available as meaningful
domain types. Established noun/verb homographs such as `span`, `lock`,
`slice`, `frame`, `seal`, `step`, and `store` remain available. A role
finding on a generic carrier cannot establish that a record is used once.
Simplex's `bucket` role, compiler corpus exemptions, export rules, and its
extra parameter-name checks have no equivalent in this projection. Parameter
names remain outside Ectropy's `word` evidence, including in foreign or
overridden signatures. The grammar uses explicit syntax and leaves alias,
type and usage resolution to the target toolchain.

### Root domain vocabulary

Declare domain atoms under `[ectropy]` in the scan root's `plumb.toml`.

```toml
[ectropy]
terms = ["qzarn"]
```

With legacy root `ectropy.toml`, put `terms` at the top level. The existing
conflict check applies when both formats declare Ectropy policy. The list
belongs to the scan root and applies across its module roots. A nested manifest
has no effect on the scan rooted above it.

The list holds up to 20 distinct spellings of 2 to 32 lowercase ASCII letters.
Entries reserved by a word role, built-in atoms or split stems, and compounds
are configuration errors (exit 2). The same split algorithm checks the list
and the terrain, using the built-in pieces and the root terms. The fixture
`qzarncode` is a compound when `qzarn` is declared. Unknown names without a
qualifying split still pass the lexical check, including in a repository that
declares terms. Separator, case, and role checks apply as usual.

The full scan counts case-insensitive whole-name matches in checked path
atoms and owned `Word` nodes, including explicit local aliases. Paths use the
existing module-root and extension boundaries. A declaration supplies usage
evidence across the scan, including when callers live in other files. The scan
uses syntactic ownership and performs no binding resolution. Bare imports and
re-exports, adopted signatures, references alone, comments, strings, and
excluded source supply no usage evidence. An unused entry yields a `word`
finding on the root manifest (exit 1).

### Structural laws

Deep blocks and deep paths are the same signal at different scales: one unit is
carrying more than one idea. Markup has its own depth axis because wrapper
composition is independent of code scope. Excessive directory width signals an
unnamed grouping. Oversized files are moved, not squeezed.

Directory width (`fanout`) counts logical child entries inside a directory.
Container self-entry files (`mod.rs`, `lib.rs`, `main.rs`, `index.*`,
`__init__.py`) describe their own directory rather than consuming a child
`fanout` slot within it. In Rust source trees outside `tests` roots, a facade
file `<stem>.rs` paired with its sibling directory `<stem>/` coalesces as one
logical module slot; under `tests` roots Cargo compiles `<stem>.rs` as an
integration-test crate, so the file and directory remain distinct entries.

The `file` law counts physical lines carrying structure. It skips blank lines
outside multiline literals and lines occupied only by parsed module wiring
(Rust `use` and bodyless `mod`, Python imports, and web script imports and
re-exports from another module) or metadata (Rust attributes and Python and
TypeScript decorators). A line shared with code, a comment, or nonblank unparsed
text still counts. Multiline literal contents count even on blank lines.

Comments are explanation that failed to become structure. They are denied by
default so pressure moves into names, types, tests, vocabulary, or an admitted
document. Migration follows the target paradigm rather than preserving source
accidents through a one-to-one translation: establish verification first, then
redesign responsibilities into the target's native shape.

Boundaries exempt a named law only on mechanically identifiable territory and
must carry a truthful reason. They never change the scan set. Coverage cannot
be exempted because unread syntax invalidates a clean result. Grants and bans
also admit no boundary: their own paths already define their territory. Grants
reserve a syntax class to named terrain; bans deny a class within named terrain
and win when both match.

`environment`, `embed`, and `lock` are sealed: they refuse everywhere a grant does not
name. For `embed`, grants name production resources. A Rust test marker still
outranks a grant: `embed` inside an item carrying `#[test]` or `#[cfg(test)]`
refuses in a granted file.

## Product shape

The repository has three crates with one dependency direction:
`cli -> kernel -> grammar`.

- `grammar` owns the parser substrate and embedded g4 resources. It produces a
  concrete tree without an ANTLR, JVM, or target-toolchain dependency.
- `kernel` lifts concrete trees into the shared structure tree, hosts thin
  adapters, and runs language-independent laws.
- `cli` owns command parsing, deterministic reporting, skill operations, and
  the embedded cookbook delivered by the binary.

There is no plugin crate and no adapter ABI. A new language contributes data
and a thin map inside the existing crates; it does not create a new dependency
direction or dynamically loaded surface.

## Structure tree

The structure tree is the contract between parser substrate, adapters, and
laws. Every node carries a shared `kind`, its law-specific `depth`, a byte span,
and child nodes. Laws never reach into lexer or parser internals. Adding a kind
is a reviewed contract change because every adapter and law shares the same
vocabulary.

The core kinds express roles, not target syntax:

- `root`, `scope`, `item`, and `literal` distinguish the source, real nesting,
  declarations, and value forms. Literal braces do not inflate scope depth.
- `comment`, `word`, and `test` expose explanation, names, and test markers to
  their respective laws. Owned `word` nodes also carry the roles proven by
  their declaration. The vocabulary projection still counts the same spans.
- `probe`, `decision`, and `atom` represent adjacent literal dispatch and one
  connected Boolean combination without exporting a language expression tree.
- `receiver` and `param` expose function responsibility. Shared receivers
  reveal an undeclared object; excessive parameters reveal an undeclared
  bundle; a named underscore binding reveals accepted but unused work.
- `tuple` and `position` expose an anonymous positional product and its ordered
  fields without assigning semantic meaning to those positions.
- `record`, `label`, and `field` expose a named product declaration, its identity,
  and its named members. An exact field-name set is its schema; types and
  declaration names are not.
- `markup` carries element depth independently of code scopes.
- `style`, `environment`, `embed`, `lock`, and `process` expose syntax whose lawful territory is
  assigned by grants or bans. `embed` binds a repository file's content or
  location into code.
- `link` exposes a path value that wires another source file in as code: a
  Rust `#[path]` value or a TypeScript import specifier.

`lock` exposes explicitly spelled native file/process locking operations. Rust
projects `std::fs::File` and `fs2::FileExt` locking operation paths and
`libc::flock`; Python projects `fcntl.flock`, `fcntl.lockf`, and
`msvcrt.locking`. The span includes the operation path, including a function
value without an immediate call. Strings, comments, ordinary File IO, typed
data Mutex/RwLock and standard IO synchronization do not acquire this role.
A same-named method on an arbitrary receiver is not evidence of this syntax.

This projection is a spelling contract, not resolved API identity or a
lifetime judgment. It does not follow imports, aliases, grouped paths,
absolute Rust paths, macro expansion, dynamic attributes, cfg or feature
selection. An explicit path inside a macro body can be visible without
proving where that macro executes. Acquiring and releasing in one scope does
not prove cleanup on error or cancellation, and ownership cleanup need not
spell an unlock. Those guarantees belong to the implementation; repository
policy and compiler-derived call evidence belong to Plumb. A clean structural
scan is never evidence that all native locking or release behavior was checked.

`process` exposes explicitly spelled Rust process-command construction and wait/spawn
entry points. Rust projects `std::process::Command` and `tokio::process::Command`
paths ending in `new`, `spawn`, `output`, or `status`, and the same methods on a
local name introduced by `use` from those modules (including `as` aliases and
simple brace imports). The span covers the operation path. Strings, comments,
same-named local types, absolute `::std` paths, re-exports under another module,
type aliases, wrapper functions, and methods on an arbitrary receiver are not
evidence of this syntax. Ban and grant path filters stay with the consumer
(Plumb); `process` is not sealed, so it stays silent until a ban or grant names
it. A clean structural scan is never evidence that all process launches were
checked.

Module roots provide the coordinate system for path depth. They neither select
files nor change law. Each scanned file belongs to the most specific matching
root; without a declaration the repository root is implicit.

The tree deliberately contains only evidence the checker can prove without
symbol resolution. A law whose evidence needs package identity or type meaning
does not belong in the shared kernel.

## Adapter contract

A language supplies an embedded structural grammar, a namespace-atom
specification, and maps from native constructs into shared kinds. It may also
rectify syntax whose surface spelling would otherwise lie to a shared law. The
constitutional checks run once over the resulting tree and are not
reimplemented per language.

Boolean conjunction and disjunction become connected `decision` trees;
parentheses and negation are transparent while calls, assignments, branches,
and statement boundaries start independent decisions. Rust closure spelling is
rectified before it can look like disjunction. Rust macro input inside a function, and braced macro input at module level, is read by the statement reader; tokens that form no Rust structure carry no evidence. TypeScript regular expressions
are opaque only where lexical expression-start rules prove them to be literals.

A Rust parameter list is read whole or refused. Every seat's pattern is read
(a name, `mut`, `ref`, `&`, `name @ …`, tuple, slice, struct and tuple-struct
patterns such as an extractor `State(s): State<S>`), as are every `self` form,
`&'a self` included, a trailing comma and a C variadic `...`. A list the reader
cannot read, such as one spelled with macro metavariables, is an unparsed
region, never an empty list, so a function that prints clean had every seat
counted.

An import or `use` rename's local name (`use a as X`, `import { a as X }`,
`import X from`, `import * as X`, and Python's `import a as X` /
`from m import a as X`) is a declared name and is `word` evidence. An imported
or re-exported path without a rename (`use a::x`, `import { x }`, plain
`pub use a::x`) is an import-like binding to an external name and stays unread
(#108). By the same name-ownership contract, direct member signatures (`fn`,
`type`, `const`) inside a Rust trait implementation (`impl ... for ...`) and
foreign declarations (`fn`, `static`, `type`) inside a Rust `extern` block
adopt externally owned names and emit no `word` evidence, while inherent `impl`
members, exported `extern` function definitions, and local `let` bindings or
nested declarations inside a trait `impl` method body remain repository-owned
declarations and still emit `word` evidence (#265). The same ownership boundary
applies to TypeScript `declare global { … }`, `declare module "…" { … }`,
and top-level `declare interface` / `export declare interface` external
`interface` headers, TypeScript class methods carrying the
explicit `override` modifier, and Python class methods carrying an explicit
`@override` or `@typing.override` decorator (PEP 698): the adopted header or
overridden method name emits no `word` evidence, while newly declared unquoted
interface members, top-level `.d.ts` non-ambient declarations, method parameters
and bodies, unannotated methods, TypeScript `override` fields and arrow
properties, unquoted object-literal methods, and Python `@override`-decorated
non-method functions remain repository-owned and stay checked by `word`
(#271, #286). Quoted external member keys inside interfaces and object literals
lie outside `word` while parameters and bodies remain checked (#286).

An `if` head that compares a dotted name (`kind`, `event.type`, `self.typed`,
`this.mode`) with `==` or `===` to a literal emits `probe`; a field read is
taken as a plain read. A call, index, optional chain, non-null assertion,
dereference, tuple field or parenthesized subject does not: a call may answer
differently each time, and the others are not one dotted name. Neither does a
right side that is not a literal, such as an enum path (`Op::Null`, `Kind.A`):
telling a constant from a variable needs symbol resolution. Two linked probes
dispatch only when they repeat one subject against different literal text; a
repeated literal is a re-test after a change, not a table. The subject is
compared as text, so a branch that steps it to another literal still links.

A braceless TypeScript body is a one-statement scope, read as the same
statement inside braces is, when it belongs to an `if`, an `else`, a `for` or
a `while`, at module level or inside a function. The statement extends through
every brace-delimited form it holds (object literal, function or arrow body,
class expression, binding pattern, type literal) to its `;`, or, where `;` is
omitted, to the next `if`, `else`, loop, `do`, `switch`, `try` or declaration
keyword. A loop head's binding is not a declaration, and neither is a
parameter name, a match-arm or `if let` binding, a closure or lambda
parameter, or a flat tuple / destructuring target in Rust or TypeScript
(#84 R4; Python parameter names and flat tuple targets are aligned to the
same unread calibration). An `if` that is itself
a braceless body links no ladder outside that body. Such a body adds a block
level as its braced spelling does.

Multi-way selection follows `if` / `else if` / `elif` scope parity: `match`
(Rust and Python) and `switch` (TypeScript/JSX) carry one `scope` level across
the construct and its immediate arm bodies, while explicit nested blocks and
inner control statements inside an arm still add depth.

TSX extends the TypeScript grammar without teaching kernel about React. Paired
elements, self-closing elements, and fragments become `markup`; brace
containers re-enter normal parsing so code scope continues independently.
Element text is text: the lexer gives markup text its own context, so quotes,
backticks, `//`, `/*` and slashes there are characters rather than string,
comment or regular-expression openers. In TSX an element starts only where an
expression can start, and a `<` that opens type parameters (`<T,>`,
`<T extends …>`, `<T>(…)`) stays code; in Svelte everything outside script,
style and `{ … }` is markup text. Template literal `${ … }` interpolations
re-enter expression reading the same way brace containers do; template text
stays literal, and an interpolated import specifier is still not `link`
evidence. The
ecosystem `use` prefix is treated as a namespace dialect, while PascalCase
components receive no compound-name exemption.

Svelte extends the same TypeScript grammar without teaching kernel about
Svelte. Script declarations, legacy reactive statements, runes, template
expressions, control blocks, snippets, special tags, components, and HTML
comments enter the shared tree through their structural roles. Template
expressions and attribute values re-enter TypeScript expression reading the way
TSX brace containers do, so arrows and function values there are read; a quoted
single-expression attribute value (`on:click="{…}"`) is the same expression,
while a quoted value that mixes text with expressions stays one string literal.
A legacy reactive block `$: { … }` is a scope, and snippet parameters count as
a function's do. Control blocks become `scope`; an `{#if}` block reads like a
script `if`: each branch is its own `scope`, and an `{#if}` or `{:else if}`
head comparing a dotted name to a literal emits `probe`, so an equality ladder
reaches `dispatch`. Elements become `markup`, and component filenames remain
path atoms subject to the same single-word law as every other source file. An
attribute name carries directive prefixes and custom property names alike, so a
directive that binds a custom property is read rather than left unparsed.

JavaScript enters through the same grammars. `.mts` and `.cts` are TypeScript;
`.js`, `.mjs`, `.cjs` and `.jsx` are read through the JSX grammar, as the
TypeScript compiler reads every JavaScript file kind. CommonJS `require("…")`
is a call, not `link` evidence. Recognized extensions and the grammar that
reads each are one table, so a recognized file always has a reader, and one
outside every scan include is a `coverage` finding.

Python enters the same grammar substrate through virtual newline, indent, and
dedent evidence carrying original byte spans. Its adapter maps suites,
declarations, parameters, docstrings, dictionaries, Boolean words, equality
probes, and the explicit `os.environ` surface into shared kinds. Parameter
names and flat tuple assignment targets are not `word` evidence, matching
Rust and TypeScript; an import rename's local name still is. An `if` or
`elif` head comparing a dotted name to a literal, bare or parenthesized, emits
`probe`, and `elif` links a ladder as `else if` does, so an equality ladder
reaches `dispatch` as in Rust and TypeScript. It does not infer test identity
from frameworks or names, invoke a Python runtime, or treat `.pyi` as source.

Rust and Python tuple expressions, patterns, and types map into shared `tuple`
and `position` evidence. TypeScript maps tuple types and destructuring, while
ordinary arrays and function argument lists remain distinct syntax. The tuple
law measures only visible arity and does not infer semantic exceptions.

Rust named-field structs and enum struct variants, Python classes with
annotated fields, and TypeScript type literals and interfaces map into shared
`record`, `label`, and `field` evidence. A struct variant is read the way a
named-field struct is: its field names are words, and its record is labeled by
the variant. TypeScript interface and type-literal member names are words, as
Rust field names are: a property, a method signature, an optional or `readonly`
member, separated by `;`, `,` or a newline. Type-literal and interface
signatures are not read as methods: a bodyless signature has no body scope, and
its parameters do not reach `param`/`receiver` (#84, function types stay
unread). Its name is `word` evidence, as a bodyless Rust trait fn's and a
TypeScript `abstract` method's already are.
Tuple structs, literals, index signatures, mapped types, and unannotated Python
assignments do not. A TypeScript object-literal key is a word only when its
unquoted name is bound to a function literal (`k: () => …`,
`k: function () { … }`), read as an unquoted method key `k() {}` is (#73, #107).
Quoted property and method keys (`"resolveId"() {}`, `"ownKeys": () => …`) name
external protocol bindings and emit no `word` evidence while their parameters
and bodies stay checked (#286). Any other value (`k: 1`, `k: ref`) makes
the key a use site, which stays unread as intended scope, the same as a Rust
struct-literal field `S { k: 1 }`. A reference-valued function key
(`followEnd: controller.followEnd`) is accepted as unread while its arrow
spelling is a word: telling the two apart needs symbol resolution (#108).
The schema law groups exact unordered field-name sets across
the admitted repository scan closure after path boundaries are applied. This is
the one repository-wide structural law; adapters still emit only per-file
evidence and never inspect another source.

Rust `include_str!`, `include_bytes!`, `include!`, and the
`CARGO_MANIFEST_DIR` token; TypeScript `import.meta.url`, `dirname`,
`filename`, and `glob` with `__dirname` and `__filename`; and Python `__file__`
become `embed` evidence. Rust `#[path]` is module wiring, a file compiled as
code rather than content or location bound as data, so it is not `embed`.
Framework conventions such as Vite `?raw` imports are not language dialect and
stay out. Runtime reads by relative path cannot be told apart from temporary
fixtures without symbol resolution.

Rust `#[path = "…"]` values and TypeScript, TSX, and Svelte string specifiers
after `from`, in a bare `import "…"`, and in a dynamic `import("…")` become
`link` evidence. The `reach` law refuses a link whose path has a `..` segment
followed later by a `src` segment: a relative path never climbs into a `src`
tree, and the recovery names the package through its `exports`. It holds
everywhere, admits no boundary, needs no grant or syntax class, and reads
neither package manifests nor test identity. Framework calls such as
`vi.mock("…")` carry framework identity rather than language syntax and stay
out, as do template specifiers that interpolate, since their path is not
visible.

Style attributes, style elements, Svelte style blocks, stylesheet imports, and
whole CSS or SCSS files become `style` evidence. CSS and SCSS internals are
intentionally not parsed today. Svelte inline style attributes and `style:`
directives, including custom properties and important modifiers, carry the
same evidence as a style block. Attribute values, comments, ordinary script
identifiers and unrelated attribute names do not become style syntax merely
because their text mentions style. A Svelte style block defaults to CSS;
static CSS, SCSS and Less language names are admitted as opaque style regions.
Unknown or dynamic language selections become loose evidence and coverage
refuses them even where style syntax is granted. This is language admission,
not validation of CSS, SCSS or Less declarations. Markdown currently exposes heading scopes
only. These are honest coverage limits, not promises that malformed syntax is
acceptable.

Per-language calibration may decide how native constructs map into the common
constitution, but it cannot contradict that constitution. Framework identity,
ecosystem dependency rules, and repository shape remain outside adapters.

## Law and configuration surface

The law catalog is the source of truth for the current named refusals and their
boundary eligibility. `ectropy law` exposes it directly; documents do not copy
an inventory that can drift. Configuration selects scan globs, module roots, domain terms,
limits, comment policy, syntax grants and bans, and justified boundaries.
Unknown fields, unknown laws, malformed globs, and empty reasons are
operational errors.

All path lists use one dialect: `*` stays within a segment, `**` crosses
segments, and a bare directory names only that directory. Scan, boundary,
grant, and ban patterns match whole paths; module patterns locate roots.

Exit zero means exactly `clean`, exit one carries findings, and exit two means
the operation itself was invalid. Invalid configuration, unreadable source, or
unparsed admitted syntax can never print `clean`. Output ordering and digests
are deterministic so the same terrain produces the same proof.

The CLI exposes scans, structure and vocabulary projections, the law catalog,
the bounded Cookbook, and stable skill management. Cookbook entries use the
shared Plumb code-addressed model. Each exact code names its trigger, a
judgment-guided solution, evidence, and the condition that deletes the entry;
Human and JSON views project the same deterministically ordered content.

## Stability boundary

Stable covers the law catalog, configuration schema, shared tree contract, CLI
semantics, deterministic output, and error model. A changed kernel contract pays
a minor-or-higher version; a patch may preserve it. Grammar breadth is not a
stable promise and may widen as coverage becomes honest. The beta channel is a
place to break before stable and carries no compatibility promise.

Current known understatements remain explicit. They are coverage work, not
authorization to claim more than the tree proves:

- Stylesheet internals and most Markdown syntax are opaque, and the fanout law
  sees only scanned files.
- `reach` does not read `vi.mock("…")` or CommonJS `require("…")` arguments
  or interpolated template specifiers, and adapters do not perform symbol
  resolution.
- Malformed TSX can sometimes distort a local parse before coverage refuses the
  unread region. Valid TSX can too: element text that opens with `(` right
  after a bare tag name (`<b>(it's)</b>`) lexes as type parameters, so quotes
  in that text still open strings.
- A labeled bare block (`name: { … }`) inside a TypeScript function body reads
  as an object literal, so its own brace adds no block level.
- `export default function () { … }` reads as a call, so its body adds no
  block level.
- A ladder links only through `else if`, `elif` or an adjacent `if`. A Rust or
  TypeScript comment between a branch's `}` and `else if` breaks the link, and
  adjacent Svelte blocks (`{/if}{#if …}`) never link, so neither reaches
  `dispatch`. A parenthesized Rust head (`if (a == 1)`) emits no `probe`.
- A quoted Svelte attribute value that mixes text with expressions stays one
  string literal, so its expressions are not read.
- Rust macro input in parentheses or brackets at module level reads as an
  expression, so items inside it give no name or parameter evidence.
- A type literal written as a function type's return in a type alias, a type
  member, a variable annotation or an `as` cast (`type T = () => { k: V }`)
  reads as a scope, so its member names are not `word` evidence.
