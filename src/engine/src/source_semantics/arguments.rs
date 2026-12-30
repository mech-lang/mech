//! Bind names once. Evaluation, conversions and failures follow source order.
//! Witnesses, parameters and effect summaries use declaration order.

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ArgumentOrder(Box<[usize]>);

impl ArgumentOrder {
    pub(crate) fn resolve<'a>(
        function: &str,
        parameters: impl ExactSizeIterator<Item = Option<&'a str>>,
        names: &[String],
    ) -> Result<Self, (&'static str, String)> {
        Self::bind_names(
            function,
            parameters,
            names,
            |_| "source-semantics/invalid-call-argument",
        )
    }

    /// Positional catalog calls can be variadic or overloaded. Only named
    /// calls require the complete, fixed list of parameter names.
    pub(crate) fn catalog(
        function: &str,
        declaration: &mech_core::FunctionTypeDeclaration,
        names: &[String],
    ) -> Result<(Self, Box<[String]>), (&'static str, String)> {
        if names.iter().all(String::is_empty) {
            return Ok((Self::default(), Box::new([])));
        }
        let parameters = if declaration.template
            == Some(mech_core::SourceSchemeTemplate::SequenceSortIndices)
            && names.len() == 4
        {
            Some(
                ["primary", "primary-order", "secondary", "secondary-order"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
            )
        } else {
            declaration.parameter_names.clone()
        }
        .ok_or_else(|| {
            (
                "source-semantics/named-arguments-unavailable",
                format!("function {function} does not declare parameter names"),
            )
        })?;
        let order = Self::bind_names(
            function,
            parameters.iter().map(|name| Some(name.as_str())),
            names,
            |name| {
                if name.is_empty() {
                    "source-semantics/too-many-call-arguments"
                } else {
                    "source-semantics/unknown-call-argument"
                }
            },
        )?;
        Ok((order, parameters))
    }

    fn bind_names<'a>(
        function: &str,
        parameters: impl ExactSizeIterator<Item = Option<&'a str>>,
        names: &[String],
        unavailable: impl Fn(&str) -> &'static str,
    ) -> Result<Self, (&'static str, String)> {
        if names.len() == parameters.len() && names.iter().all(String::is_empty) {
            return Ok(Self::default());
        }
        let parameters: Vec<_> = parameters.collect();
        let mut used = vec![false; parameters.len()];
        let mut ordinals = Vec::with_capacity(names.len());
        for supplied in names {
            let ordinal = if supplied.is_empty() {
                used.iter().position(|taken| !taken)
            } else {
                parameters
                    .iter()
                    .position(|&name| name == Some(supplied.as_str()))
            }
            .ok_or_else(|| {
                (
                    unavailable(supplied),
                    if supplied.is_empty() {
                        format!("function {function} has no unbound parameter")
                    } else {
                        format!("function {function} has no available parameter {supplied}")
                    },
                )
            })?;
            if std::mem::replace(&mut used[ordinal], true) {
                return Err((
                    "source-semantics/duplicate-call-argument",
                    format!("parameter {supplied} is supplied twice"),
                ));
            }
            ordinals.push(ordinal);
        }
        if used.contains(&false) {
            return Err((
                "source-semantics/missing-call-argument",
                format!("function {function} requires all declared arguments"),
            ));
        }
        Ok(Self(ordinals.into_boxed_slice()))
    }

    pub(crate) fn machine<'a>(
        name: &str,
        parameters: impl ExactSizeIterator<Item = Option<&'a str>>,
        names: &[String],
    ) -> Result<Self, (&'static str, String)> {
        Self::resolve(name, parameters, names).map_err(|(code, message)| {
            let code = match code {
                "source-semantics/duplicate-call-argument" => {
                    "source-semantics/duplicate-fsm-argument"
                }
                "source-semantics/missing-call-argument" => "source-semantics/missing-fsm-argument",
                _ => "source-semantics/unknown-fsm-argument",
            };
            (code, message)
        })
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn evaluate_first(&mut self, arity: usize, first: usize) {
        if first != 0 {
            if self.0.is_empty() {
                self.0 = (0..arity).collect();
            }
            self.0[..=first].rotate_right(1);
        }
    }

    pub(crate) fn parameter(&self, source: usize) -> usize {
        self.0.get(source).copied().unwrap_or(source)
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn valid_for(&self, arity: usize) -> bool {
        self.0.is_empty()
            || self.0.len() == arity
                && self
                    .0
                    .iter()
                    .enumerate()
                    .all(|(i, &n)| n < arity && !self.0[..i].contains(&n))
    }

    /// Evaluate in source order, with each formal's context, before moving
    /// the results to declaration order. A caller can supply a produced edge
    /// (receiver or pipeline carrier) in place of a source expression.
    pub(crate) fn evaluate<A, T, E>(
        &self,
        arguments: impl IntoIterator<Item = A>,
        mut lower: impl FnMut(usize, A) -> Result<T, E>,
    ) -> Result<Vec<T>, E> {
        let values = arguments
            .into_iter()
            .enumerate()
            .map(|(source, argument)| lower(self.parameter(source), argument))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(self.bind(values))
    }

    /// Move each evaluated argument to its parameter without cloning values.
    pub(crate) fn bind<T>(&self, mut values: Vec<T>) -> Vec<T> {
        if self.0.is_empty() {
            return values;
        }
        debug_assert_eq!(values.len(), self.0.len());
        let mut positions = self.0.clone();
        for i in 0..positions.len() {
            while i != positions[i] {
                let to = positions[i];
                values.swap(i, to);
                positions.swap(i, to);
            }
        }
        values
    }
}
