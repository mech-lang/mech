use super::*;

type Result<T> = std::result::Result<T, String>;

/// A kirby is one balanced token at statement level. Its own grammar resolves
/// the role of delimiters, extents, nested kind values and unit expressions.
fn tokens(source: &str) -> Result<Vec<(usize, &str)>> {
    let mut rest = source;
    let mut line = 1;
    let mut out = vec![];
    while let Some(first) = rest.chars().next() {
        if rest.starts_with("--") {
            rest = rest.trim_start_matches(|c| c != '\n');
            continue;
        }
        let mut end = first.len_utf8();
        if rest.starts_with("~>")
            || rest.starts_with("=>")
            || rest.starts_with("<-")
            || rest.starts_with("<+")
            || rest.starts_with("+>")
            || matches!(
                rest.get(..2),
                Some(":=" | "+=" | "-=" | "*=" | "/=" | "%=" | "==" | "!=" | ">=" | "<=")
            )
        {
            end = 2;
        } else if rest.starts_with("::=") || rest.starts_with("..=") {
            end = 3;
        } else if rest.starts_with("..") {
            end = 2;
        } else if first == '<' && rest[1..].starts_with(|x: char| !x.is_whitespace()) {
            let mut depth = 1;
            let mut prev = '<';
            for (idx, c) in rest.char_indices().skip(1) {
                match c {
                    '<' => depth += 1,
                    '>' if prev != '=' => depth -= 1,
                    _ => (),
                }
                if depth == 0 {
                    end = idx + 1;
                    break;
                }
                prev = c;
            }
            if depth != 0 {
                return Err(format!("line {line}: unclosed kirby"));
            }
        } else if first == '"' {
            let mut escaped = false;
            for (idx, c) in rest.char_indices().skip(1) {
                if !escaped && c == '"' {
                    end = idx + 1;
                    break;
                }
                escaped = !escaped && c == '\\';
            }
            if end == 1 {
                return Err(format!("line {line}: unclosed string"));
            }
        } else if first.is_ascii_digit() {
            let bytes = rest.as_bytes();
            while end < bytes.len() {
                match bytes[end] {
                    b'0'..=b'9' | b'_' => (),
                    b'.' | b'/' if bytes.get(end + 1).is_some_and(u8::is_ascii_digit) => (),
                    b'e' | b'E' if bytes.get(end + 1).is_some_and(|x| *x == b'+' || *x == b'-') => {
                        end += 1
                    }
                    b'e' | b'E' => (),
                    _ => break,
                }
                end += 1;
            }
            if rest[end..].starts_with('i') && !bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
                end += 1;
            }
            if rest[end..].starts_with(['f', 'u', 'i', 'c', 'r']) {
                end += rest[end..]
                    .chars()
                    .take_while(char::is_ascii_alphanumeric)
                    .count();
            }
        } else if first.is_alphabetic() || first == '@' || first == '_' {
            for (idx, c) in rest.char_indices().skip(1) {
                if c.is_alphanumeric()
                    || matches!(c, '-' | '/' | '_' | '^' | '+')
                    || c == ':' && rest[idx..].starts_with("://")
                    || first == '@'
                        && c == '.'
                        && rest[idx + 1..].starts_with(char::is_alphanumeric)
                {
                    end = idx + c.len_utf8();
                } else {
                    break;
                }
            }
        }
        let token = &rest[..end];
        if first == '\n' || !first.is_whitespace() {
            out.push((line, token));
        }
        line += token.matches('\n').count();
        rest = &rest[end..];
    }
    Ok(out)
}

pub fn parse(source: &str) -> Result<Vec<Statement>> {
    // Unicode kirbies are delimiters only in code. A string containing
    // angle brackets must reach a provider byte for byte.
    let mut quoted = false;
    let mut escaped = false;
    let mut comment = false;
    let mut previous = ' ';
    let normalized = source
        .chars()
        .map(|c| {
            if c == '\n' {
                comment = false;
            }
            if !quoted && previous == '-' && c == '-' {
                comment = true;
            }
            if !comment && !escaped && c == '"' {
                quoted = !quoted;
            }
            escaped = quoted && !escaped && c == '\\';
            previous = c;
            match c {
                '⟨' if !quoted && !comment => '<',
                '⟩' if !quoted && !comment => '>',
                _ => c,
            }
        })
        .collect::<String>();
    let mut parser = Parser {
        words: tokens(&normalized)?,
        pos: 0,
        depth: 0,
    };
    let mut result = vec![];
    parser.separators();
    while !parser.peek().is_empty() {
        let statement = parser
            .statement()
            .map_err(|e| format!("line {}: {e}", parser.line()))?;
        if !matches!(parser.peek(), "" | "\n" | ";") {
            return Err(format!(
                "line {}: unexpected {:?}",
                parser.line(),
                parser.peek()
            ));
        }
        result.push(statement);
        parser.separators();
    }
    Ok(result)
}

struct Parser<'a> {
    words: Vec<(usize, &'a str)>,
    pos: usize,
    depth: usize,
}
impl<'a> Parser<'a> {
    fn at(&self, n: usize) -> &'a str {
        self.words.get(self.pos + n).map_or("", |t| t.1)
    }
    fn line(&self) -> usize {
        self.words
            .get(self.pos)
            .or(self.words.last())
            .map_or(1, |t| t.0)
    }
    fn peek(&self) -> &'a str {
        self.at(0)
    }
    fn take(&mut self) -> Result<&'a str> {
        let token = self.peek();
        if token.is_empty() {
            return Err("unexpected end of input".into());
        }
        self.pos += 1;
        Ok(token)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn need(&mut self, s: &str) -> Result<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(format!("expected {s}, found {:?}", self.peek()))
        }
    }
    fn separators(&mut self) {
        while self.eat("\n") || self.eat(";") {}
    }
    fn kirby(&mut self) -> Option<String> {
        if self.peek().starts_with('<') && self.peek().ends_with('>') {
            let k = self.peek();
            self.pos += 1;
            Some(k.into())
        } else {
            None
        }
    }
    fn kind(&mut self) -> Result<String> {
        self.kirby()
            .ok_or_else(|| format!("expected a kind at {:?}", self.peek()))
    }
    fn tail(&mut self) -> Result<String> {
        let mut s = String::new();
        while !matches!(self.peek(), "" | "\n" | ";") {
            s.push_str(self.take()?);
        }
        if s.is_empty() {
            Err("expected a selector".into())
        } else {
            Ok(s)
        }
    }
    fn statement(&mut self) -> Result<Statement> {
        let line = self.line();
        let form = if self.eat("~>") {
            let event = self.take()?;
            identifier(event)?;
            self.need("{")?;
            self.separators();
            let mut statements = vec![];
            while !self.eat("}") {
                if self.peek() == "~>" || self.at(1) == "(" && self.is_function() {
                    return Err("a turn handler cannot contain a declaration".into());
                }
                statements.push(self.statement()?);
                self.separators();
            }
            Form::Handler {
                event: event.into(),
                statements,
            }
        } else if self.eat("+>") {
            let alias = if self.at(1) == ":=" {
                let name = self.take()?.into();
                self.pos += 1;
                Some(name)
            } else {
                None
            };
            Form::Import {
                selector: self.tail()?,
                alias,
            }
        } else if self.eat("<+") {
            Form::Export(self.tail()?)
        } else if self.peek().starts_with('<') && matches!(self.at(1), ":=" | "::=") {
            let name = self.kind()?;
            let nominal = self.take()? == "::=";
            let value = if self.peek().starts_with('<') {
                self.kind()?
            } else {
                self.tail()?
            };
            Form::Kind {
                name,
                value,
                nominal,
            }
        } else if self.at(1) == "(" && self.is_function() {
            if self.depth >= 32 {
                return Err("function nesting limit exceeded".into());
            }
            self.depth += 1;
            let function = self.function()?;
            self.depth -= 1;
            Form::Function(function)
        } else if self.peek().starts_with('@') && self.at(1) == ":=" {
            let name = self.take()?.into();
            self.pos += 1;
            let provider = self.take()?.into();
            let view = self.tail()?;
            Form::Context {
                name,
                provider,
                view,
            }
        } else {
            let mutable = self.eat("~");
            if self.at(1) == ":=" || self.at(1).starts_with('<') && self.at(2) == ":=" {
                let name = self.take()?.to_owned();
                identifier(&name)?;
                let annotation = self.kirby();
                self.need(":=")?;
                while self.eat("\n") {}
                Form::Define {
                    name,
                    annotation,
                    mutable,
                    value: self.expr(0)?,
                }
            } else {
                if mutable {
                    return Err("expected a mutable binding".into());
                }
                let target = self.expr(0)?;
                if matches!(self.peek(), "=" | "<-" | "+=" | "-=" | "*=" | "/=" | "%=") {
                    let operator = self.take()?.into();
                    Form::Update {
                        target,
                        operator,
                        value: self.expr(0)?,
                    }
                } else {
                    Form::Evaluate(target)
                }
            }
        };
        Ok(Statement { line, form })
    }
    fn is_function(&self) -> bool {
        let mut depth = 0;
        for i in 1..self.words.len() - self.pos {
            match self.at(i) {
                "(" => depth += 1,
                ")" => {
                    depth -= 1;
                    if depth == 0 {
                        return self.at(i + 1) == "=>";
                    }
                }
                _ => (),
            }
        }
        false
    }
    fn function(&mut self) -> Result<Function> {
        let name = self.take()?;
        identifier(name)?;
        self.need("(")?;
        let mut inputs = vec![];
        if !self.eat(")") {
            loop {
                let n = self.take()?;
                identifier(n.trim_start_matches('@'))?;
                inputs.push((n.into(), self.kind()?));
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        self.need("=>")?;
        let (output, result) = if self.eat("(") {
            let n = self.take()?;
            identifier(n)?;
            let k = self.kind()?;
            self.need(")")?;
            (Some(n.into()), k)
        } else {
            (None, self.kind()?)
        };
        let body = if self.eat(":=") {
            self.separators();
            let mut lines = vec![];
            while !self.eat(".") {
                if self.peek().is_empty() {
                    return Err(format!("expected . to finish {name}"));
                }
                lines.push(self.statement()?);
                if !matches!(self.peek(), "." | "\n" | ";") {
                    return Err(format!("expected end of statement at {}", self.peek()));
                }
                self.separators();
            }
            Body::Block(lines)
        } else {
            self.separators();
            let mut arms = vec![];
            while self.eat("├") || self.eat("└") {
                let tuple = self.eat("(");
                let mut patterns = vec![];
                loop {
                    patterns.push(if self.eat("*") {
                        None
                    } else {
                        Some(self.expr(1)?)
                    });
                    if !tuple || !self.eat(",") {
                        break;
                    }
                }
                if tuple {
                    self.need(")")?;
                }
                let guard = if self.eat("if") || self.eat("|") {
                    Some(self.expr(1)?)
                } else {
                    None
                };
                self.need("=>")?;
                arms.push(Arm {
                    patterns,
                    guard,
                    value: self.expr(0)?,
                });
                if self.eat(".") {
                    break;
                }
                self.separators();
            }
            if arms.is_empty() {
                return Err("expected := or match arms".into());
            }
            Body::Match(arms)
        };
        Ok(Function {
            name: name.into(),
            inputs,
            output,
            result,
            body,
        })
    }
    fn expr(&mut self, min: u8) -> Result<Expr> {
        if self.depth >= 96 {
            return Err("expression nesting limit exceeded".into());
        }
        self.depth += 1;
        let mut value = self.atom(min)?;
        let mut length = 0;
        loop {
            length += 1;
            if length > 128 {
                return Err("expression exceeds the nesting limit".into());
            }
            if self.eat("[") {
                let index = self.expr(0)?;
                self.need("]")?;
                value = Expr::Index(Box::new(value), Box::new(index));
                continue;
            }
            if self.peek() == "." && self.at(1).starts_with(char::is_alphabetic) {
                self.pos += 1;
                value = Expr::Field(Box::new(value), self.take()?.into());
                continue;
            }
            if min == 0 && self.peek() == "|" && self.at(2) == ">" {
                self.pos += 1;
                let count = self.take()?.to_owned();
                self.need(">")?;
                let callback = self.take()?.to_owned();
                identifier(&callback)?;
                value = Expr::Pipe {
                    initial: Box::new(value),
                    count,
                    callback,
                };
                continue;
            }
            let precedence = match self.peek() {
                "==" | "!=" | ">" | "<" | ">=" | "<=" | "⊊" => 1,
                ".." | "..=" => 2,
                "+" | "-" => 3,
                "*" | "/" | "%" => 4,
                "^" => 5,
                _ => break,
            };
            if precedence < min {
                break;
            }
            let op = self.take()?.into();
            value = Expr::Binary(Box::new(value), op, Box::new(self.expr(precedence + 1)?));
        }
        self.depth -= 1;
        Ok(value)
    }
    fn atom(&mut self, min: u8) -> Result<Expr> {
        if let Some(k) = self.kirby() {
            return Ok(Expr::Kind(k));
        }
        let first = self.take()?;
        Ok(match first {
            "-" => Expr::Negate(Box::new(self.expr(6)?)),
            "true" | "false" => Expr::Bool(first == "true"),
            "(" => {
                // Inspect only the parameter list. Nested calls and ordinary
                // tuple expressions use the normal expression parser.
                if min == 0
                    && self.words[self.pos..]
                        .iter()
                        .position(|(_, word)| matches!(*word, "(" | ")" | "\n"))
                        .is_some_and(|i| self.at(i) == ")" && self.at(i + 1) == "=>")
                {
                    let mut inputs = vec![];
                    if !self.eat(")") {
                        loop {
                            let name = self.take()?;
                            identifier(name.trim_start_matches('@'))?;
                            inputs.push((name.into(), self.kirby()));
                            if self.eat(")") {
                                break;
                            }
                            self.need(",")?;
                        }
                    }
                    self.need("=>")?;
                    return Ok(Expr::Lambda(inputs, Box::new(self.expr(0)?)));
                }
                let mut items = self.arguments()?;
                if items.len() == 1 {
                    items.remove(0)
                } else {
                    Expr::Tuple(items)
                }
            }
            "|" => self.table()?,
            "[" => {
                let mut rows = vec![];
                let mut row = vec![];
                while !self.eat("]") {
                    row.push(self.expr(0)?);
                    if self.eat("|") {
                        let name = self.take()?.into();
                        self.need("<-")?;
                        let source = Box::new(self.expr(0)?);
                        let guard = if self.eat(",") {
                            Some(Box::new(self.expr(0)?))
                        } else {
                            None
                        };
                        self.need("]")?;
                        if row.len() != 1 || !rows.is_empty() {
                            return Err("expected one comprehension result".into());
                        }
                        return Ok(Expr::Comprehension {
                            value: Box::new(row.remove(0)),
                            name,
                            source,
                            guard,
                        });
                    }
                    if self.eat(";") || self.eat("\n") {
                        rows.push(std::mem::take(&mut row));
                    } else {
                        self.eat(",");
                    }
                }
                if !row.is_empty() {
                    rows.push(row);
                }
                Expr::Matrix(rows)
            }
            "{" => {
                let mut fields = vec![];
                let mut keys = vec![];
                let mut values = vec![];
                while !self.eat("}") {
                    if self.at(1) == ":" && self.peek().starts_with(char::is_alphabetic) {
                        let n = self.take()?.to_owned();
                        self.pos += 1;
                        fields.push((n, self.expr(0)?));
                    } else {
                        let key = self.expr(0)?;
                        if self.eat(":") {
                            keys.push((key, self.expr(0)?));
                        } else {
                            values.push(key);
                        }
                    }
                    if self.peek() != "}" {
                        self.need(",")?;
                    }
                }
                match (fields.is_empty(), keys.is_empty(), values.is_empty()) {
                    (false, true, true) => Expr::Record(fields),
                    (true, false, true) => Expr::Map(keys),
                    (true, true, _) => Expr::Set(values),
                    _ => return Err("mixed collection literal".into()),
                }
            }
            text if text.starts_with('"') => Expr::Text(
                text[1..text.len() - 1]
                    .replace("\\\"", "\"")
                    .replace("\\n", "\n"),
            ),
            n if n.starts_with(|c: char| c.is_ascii_digit()) => {
                let mut suffix = self.kirby();
                let mut number = n;
                for repr in [
                    "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "f32",
                    "f64", "r64", "c32", "c64", "cr64",
                ] {
                    if let Some(raw) = n.strip_suffix(repr) {
                        if suffix.is_some() {
                            return Err("duplicate numeric suffix".into());
                        }
                        number = raw;
                        suffix = Some(format!("<{repr}>"));
                        break;
                    }
                }
                if number.as_bytes().iter().enumerate().any(|(i, c)| {
                    *c == b'_'
                        && (!number.as_bytes()[i - 1].is_ascii_digit()
                            || !number.as_bytes().get(i + 1).is_some_and(u8::is_ascii_digit))
                }) {
                    return Err("numeric separators must occur between digits".into());
                }
                Expr::Number(number.replace('_', ""), suffix)
            }
            name if name.starts_with(['@', '_']) || name.starts_with(char::is_alphabetic) => {
                if name.starts_with('@') {
                    Expr::Name(name.into())
                } else if let Some((receiver, member)) = name.split_once('_') {
                    if member.is_empty()
                        || member.contains('_')
                        || receiver.is_empty()
                        || self.peek() == "("
                    {
                        return Err(format!(
                            "use {} for a name or an explicit call",
                            name.replace('_', "-")
                        ));
                    }
                    Expr::Project(receiver.into(), member.into())
                } else if self.eat("(") {
                    Expr::Call(name.into(), self.arguments()?)
                } else if min == 0 && self.eat("=>") {
                    Expr::Lambda(vec![(name.into(), None)], Box::new(self.expr(0)?))
                } else {
                    Expr::Name(name.into())
                }
            }
            _ => return Err(format!("expected expression, found {first:?}")),
        })
    }
    /// A bar ends a row in the inline form. The multiline form also uses a
    /// leading bar on each row. A newline without a bar begins a new statement.
    fn table(&mut self) -> Result<Expr> {
        let mut columns = Vec::new();
        while !self.eat("|") {
            let name = self.take()?;
            identifier(name)?;
            if columns.iter().any(|(n, _)| n == name) {
                return Err(format!("duplicate column '{name}'"));
            }
            columns.push((name.to_owned(), self.kind()?));
            self.eat(",");
        }
        if columns.is_empty() {
            return Err("a table requires at least one column".into());
        }
        let mut rows = Vec::new();
        loop {
            if self.peek() == "\n" && self.at(1) == "|" {
                self.pos += 2;
            } else if matches!(self.peek(), "" | "\n" | ";" | "." | "," | ")" | "]" | "}") {
                break;
            }
            let mut row = Vec::with_capacity(columns.len());
            while !self.eat("|") {
                if row.len() == columns.len() {
                    return Err(format!("expected '|' after table row {}", rows.len() + 1));
                }
                row.push(self.expr(1)?);
                self.eat(",");
            }
            if row.len() != columns.len() {
                return Err(format!(
                    "table row {} requires {} cells, found {}",
                    rows.len() + 1,
                    columns.len(),
                    row.len()
                ));
            }
            rows.push(row);
        }
        Ok(Expr::Table { columns, rows })
    }
    fn arguments(&mut self) -> Result<Vec<Expr>> {
        let mut items = vec![];
        if !self.eat(")") {
            loop {
                items.push(self.expr(0)?);
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        Ok(items)
    }
}
