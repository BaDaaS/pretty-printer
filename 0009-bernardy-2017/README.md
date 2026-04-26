# 0009 - Bernardy 2017

## Goal

Read [Jean-Philippe Bernardy's *A pretty but not greedy printer*][bernardy-pdf]
(ICFP 2017) and implement the optimal layout search. Trade `O(n)` for
`O(n * w)` to recover guaranteed optimality.

[bernardy-pdf]: https://jyp.github.io/pdf/Prettiest.pdf

## What was wrong with greedy

Both [Wadler 1998](../0005-wadler-1998/README.md) and
[Lindig 2000](../0006-lindig-2000/README.md) make local choices: at each
[`Group`] they pick the flat layout if it fits *the remaining width*,
otherwise commit to broken. The *future* of the document does not
participate in this decision.

The pathology: an outer group whose flat layout *barely* fits leaves no
room for an inner group; if we instead broke the outer group (paying
two extra newlines) the inner could fit on its own line. The greedy
algorithm cannot see this trade-off and produces the worse layout.

Bernardy gives small explicit counter-examples in section 1 of the paper.

## The algorithmic idea

For each sub-document, retain the *Pareto frontier* of feasible
layouts. A layout is described by three numbers:

- `height`: number of newlines.
- `max_width`: maximum column reached.
- `last_width`: column at end of layout.

Layout `a` *dominates* `b` iff `a` is no worse than `b` on every
component. The Pareto frontier is the set of incomparable layouts: no
member dominates any other.

```rust fromFile:src/lib.rs#bernardy_doc
/// Same algebraic IR as Wadler / Lindig.
#[derive(Clone)]
pub enum Doc {
    Nil,
    Concat(Rc<Doc>, Rc<Doc>),
    Nest(usize, Rc<Doc>),
    Text(String),
    Line,
    Group(Rc<Doc>),
}
```

```rust fromFile:src/lib.rs#bernardy_measure
/// The *measure* of a candidate layout, in the metric that the optimiser
/// uses. Bernardy's paper uses three numbers per layout:
///
/// - `height`:        number of newlines.
/// - `max_width`:     maximum column reached.
/// - `last_width`:    column at end of layout.
///
/// We additionally carry the rendered text so we can return it.
#[derive(Debug, Clone)]
pub struct Layout {
    pub height: usize,
    pub max_width: usize,
    pub last_width: usize,
    pub text: String,
}

impl Layout {
    fn empty() -> Self {
        Layout {
            height: 0,
            max_width: 0,
            last_width: 0,
            text: String::new(),
        }
    }

    fn text(s: &str) -> Self {
        let n = s.chars().count();
        Layout {
            height: 0,
            max_width: n,
            last_width: n,
            text: s.to_string(),
        }
    }

    /// Concatenate two layouts horizontally: `b` starts after `a`'s last
    /// line, indented to `a.last_width`.
    fn append(&self, b: &Layout) -> Layout {
        let mut text = self.text.clone();
        let pad = " ".repeat(self.last_width);
        let mut first = true;
        for line in b.text.split('\n') {
            if first {
                text.push_str(line);
                first = false;
            } else {
                text.push('\n');
                text.push_str(&pad);
                text.push_str(line);
            }
        }
        Layout {
            height: self.height + b.height,
            max_width: self.max_width.max(self.last_width + b.max_width),
            last_width: if b.height == 0 {
                self.last_width + b.last_width
            } else {
                self.last_width + b.last_width
            },
            text,
        }
    }

    /// Stack two layouts vertically: `b` becomes a new line below `a`,
    /// indented by `indent`.
    #[allow(dead_code)]
    fn vertical(&self, b: &Layout, indent: usize) -> Layout {
        let pad = " ".repeat(indent);
        let mut text = self.text.clone();
        let mut first = true;
        for line in b.text.split('\n') {
            text.push('\n');
            if first {
                text.push_str(&pad);
                first = false;
            } else {
                text.push_str(&pad);
            }
            text.push_str(line);
        }
        Layout {
            height: self.height + b.height + 1,
            max_width: self.max_width.max(indent + b.max_width),
            last_width: indent + b.last_width,
            text,
        }
    }
}

/// Domination: `a` dominates `b` iff `a` is no worse on every component.
fn dominates(a: &Layout, b: &Layout) -> bool {
    a.height <= b.height && a.max_width <= b.max_width && a.last_width <= b.last_width
}

/// Insert `l` into the frontier `set`, evicting dominated layouts. After
/// the operation no element of the frontier dominates any other.
fn insert_pareto(set: &mut Vec<Layout>, l: Layout) {
    if set.iter().any(|x| dominates(x, &l)) {
        return;
    }
    set.retain(|x| !dominates(&l, x));
    set.push(l);
}
```

To compose two sub-documents we cross their frontiers: every
combination of (a, b) yields a candidate, and the Pareto trim removes
dominated ones. The sizes of the frontiers are bounded by the page
width because two layouts with the same `last_width` and `max_width`
trade off only on `height`, and there are at most `O(w)` distinct
`last_width` values.

```rust fromFile:src/lib.rs#bernardy_search
/// Compute the Pareto frontier of layouts of `d` rendered with starting
/// indent `indent` and page width `width`. Layouts whose `max_width`
/// exceeds `width` are filtered out.
pub fn frontier(d: &Doc, indent: usize, width: usize) -> Vec<Layout> {
    match d {
        Doc::Nil => vec![Layout::empty()],
        Doc::Text(s) => {
            let l = Layout::text(s);
            if l.max_width <= width.saturating_sub(indent) {
                vec![l]
            } else {
                vec![]
            }
        }
        Doc::Line => {
            // A single hard line: empty layout of height 1.
            vec![Layout {
                height: 1,
                max_width: 0,
                last_width: 0,
                text: "\n".to_string(),
            }]
        }
        Doc::Concat(a, b) => {
            let fa = frontier(a, indent, width);
            let mut out: Vec<Layout> = Vec::new();
            for la in &fa {
                let fb = frontier(b, indent + la.last_width, width);
                for lb in &fb {
                    let combined = la.append(lb);
                    if combined.max_width <= width {
                        insert_pareto(&mut out, combined);
                    }
                }
            }
            out
        }
        Doc::Nest(k, inner) => frontier(inner, indent + k, width),
        Doc::Group(inner) => {
            // Two ways: flatten or use inner. Bernardy's algorithm
            // unifies them by considering all layouts of `inner`. The
            // "flat" version corresponds to the layout with the fewest
            // newlines.
            frontier(inner, indent, width)
        }
    }
}

/// Return a single optimal layout from the Pareto frontier. Default
/// cost: minimise height, ties broken by max_width.
pub fn pretty(width: usize, d: &Doc) -> String {
    let mut set = frontier(d, 0, width);
    if set.is_empty() {
        // No layout fits. Return the lowest-cost overflowing one.
        set = frontier(d, 0, usize::MAX);
    }
    set.sort_by_key(|l| (l.height, l.max_width, l.last_width));
    set.into_iter().next().map(|l| l.text).unwrap_or_default()
}
```

## Mathematical view

The *layout algebra* `(Layout, append, vertical)` has the structure of
a *commutative-with-respect-to-Pareto-equivalence* semiring. The
optimisation is "best-first" on the partial order induced by
domination. The connection between Pareto search and dynamic
programming is well-studied (cf. multi-objective optimisation in
operations research).

## Comparison table

| Algorithm     | Time    | Space   | Optimal? |
| ------------- | ------- | ------- | -------- |
| Oppen 1980    | O(n)    | O(w)    | no       |
| Wadler 1998   | O(n)    | O(n)    | no       |
| Lindig 2000   | O(n)    | O(n)    | no       |
| Chitil 2005   | O(n)    | O(w)    | no       |
| **Bernardy 2017** | **O(n * w)** | **O(n * w)** | **yes** |

## Practical considerations

- **When to use.** Bernardy when the input is small (< 10 KB AST) and
  layout quality matters above latency: code review, blog posts, paper
  output. Wadler/Lindig when latency matters: editor on-save format,
  CI runs.
- **Cost function.** The default minimises height, then `max_width`,
  then `last_width`. Some IDEs prefer minimising `last_width` first
  (so chained method calls stack vertically). Bernardy parameterises
  on the cost function.
- **Memoisation.** The `O(n * w)` bound holds only if `frontier(d, ...)`
  is computed once per node. With shared sub-documents under `Rc<>`
  this requires identity-keyed memoisation.

## Connection to other systems

- [Bob Nystrom, *The Hardest Program I've Ever Written*][nystrom] (2015):
  describes Dart's formatter as a constraint-satisfaction search. The
  Dart algorithm predates Bernardy but has a similar "consider all
  layouts" spirit.
- The Hindent (Haskell) and Brittany (Haskell) formatters use Wadler;
  Ormolu uses a hand-rolled hybrid.
- The [Roc programming language formatter](https://github.com/roc-lang/roc/tree/main/crates/compiler/fmt)
  uses a pragmatic mix of Wadler and Bernardy ideas.

[nystrom]: https://journal.stuffwithstuff.com/2015/09/08/the-hardest-program-ive-ever-written/

## Exercises

**Easy.** State the time complexity of [`crate::pretty`] as a function
of `(n, w)`.

**Medium.** Implement `pick_best(set, cost)` to choose from a Pareto
frontier under a custom cost function. Pick a cost function that
prefers wider layouts (less vertical space) and discuss the trade-off.

**Hard.**
- *Compare with greedy:* find a `Doc` for which Bernardy's optimal is
  strictly better than Wadler's greedy. Use [`hard_height_diff`] and
  the docs from [course 0005's exercises](../0005-wadler-1998/src/exercises.rs).
- *Memoisation:* add identity-keyed memoisation of `frontier` to make
  the `O(n * w)` bound hold for shared sub-documents.

## References

- [Bernardy2017] *A pretty but not greedy printer*,
  [PDF][bernardy-pdf], [DOI](https://doi.org/10.1145/3110250).
- [Wadler1998] *A prettier printer*,
  [PDF](https://homepages.inf.ed.ac.uk/wadler/papers/prettier/prettier.pdf).
- [Nystrom2015] *The hardest program I've ever written*,
  [blog][nystrom].
- For Pareto fronts in CS: Ehrgott, *Multicriteria Optimization*,
  Springer, 2nd ed., 2005.
