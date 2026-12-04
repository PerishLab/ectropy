use super::stored;

const FORMS: &[Form] = &[
    Form::plain("s", 4),
    Form::plain("es", 5),
    Form::extend("ies", 5, "y"),
    Form::extend("ed", 4, "e"),
    Form::plain("ed", 5),
    Form::extend("ied", 5, "y"),
    Form::double("ed", 6),
    Form::plain("ing", 6),
    Form::extend("ing", 6, "e"),
    Form::double("ing", 7),
    Form::plain("er", 5),
    Form::extend("er", 5, "e"),
    Form::extend("ier", 6, "y"),
    Form::double("er", 6),
    Form::plain("est", 6),
    Form::extend("est", 6, "e"),
    Form::extend("iest", 6, "y"),
    Form::plain("ly", 5),
    Form::extend("ily", 6, "y"),
    Form::plain("ness", 7),
    Form::plain("ment", 7),
    Form::plain("less", 7),
    Form::plain("able", 7),
    Form::extend("able", 7, "e"),
];

const DERIVED: &[Form] = &[
    Form::plain("ion", 6),
    Form::extend("ion", 6, "e"),
    Form::plain("ation", 8),
    Form::extend("ation", 8, "e"),
    Form::plain("sion", 7),
    Form::extend("sion", 7, "d"),
    Form::extend("sion", 7, "de"),
    Form::extend("sion", 7, "t"),
    Form::plain("or", 6),
    Form::extend("or", 6, "e"),
    Form::plain("ive", 6),
    Form::extend("ive", 6, "e"),
    Form::plain("ant", 6),
    Form::extend("ant", 6, "e"),
    Form::plain("ent", 6),
    Form::extend("ent", 6, "e"),
    Form::plain("ance", 7),
    Form::extend("ance", 7, "e"),
    Form::plain("ence", 7),
    Form::extend("ence", 7, "e"),
    Form::plain("ity", 6),
    Form::extend("ity", 6, "e"),
    Form::plain("al", 6),
    Form::extend("al", 6, "e"),
];

struct Form {
    tail: &'static str,
    minimum: usize,
    change: Change,
}

enum Change {
    Plain,
    Extend(&'static str),
    Double,
}

impl Form {
    const fn plain(tail: &'static str, minimum: usize) -> Self {
        Self {
            tail,
            minimum,
            change: Change::Plain,
        }
    }

    const fn extend(tail: &'static str, minimum: usize, extra: &'static str) -> Self {
        Self {
            tail,
            minimum,
            change: Change::Extend(extra),
        }
    }

    const fn double(tail: &'static str, minimum: usize) -> Self {
        Self {
            tail,
            minimum,
            change: Change::Double,
        }
    }

    fn fits(&self, word: &str) -> bool {
        if word.len() < self.minimum || (self.tail == "s" && word.ends_with("ss")) {
            return false;
        }
        let Some(base) = word.strip_suffix(self.tail) else {
            return false;
        };
        match self.change {
            Change::Plain => stored(base),
            Change::Extend(extra) => stored(&format!("{base}{extra}")),
            Change::Double => doubled(base),
        }
    }
}

pub(super) fn known(word: &str) -> bool {
    inflected(word) || matches(DERIVED, word) || plural(word)
}

pub(super) fn inflected(word: &str) -> bool {
    matches(FORMS, word)
}

fn matches(forms: &[Form], word: &str) -> bool {
    forms.iter().any(|form| form.fits(word))
}

fn plural(word: &str) -> bool {
    if !word.ends_with("ss")
        && word
            .strip_suffix('s')
            .is_some_and(|base| matches(DERIVED, base))
    {
        return true;
    }
    word.strip_suffix("es")
        .is_some_and(|base| matches(DERIVED, base))
        || word
            .strip_suffix("ies")
            .is_some_and(|base| matches(DERIVED, &format!("{base}y")))
}

fn doubled(base: &str) -> bool {
    let Some((last, rest)) = base.as_bytes().split_last() else {
        return false;
    };
    rest.last() == Some(last) && base.get(..rest.len()).is_some_and(stored)
}
