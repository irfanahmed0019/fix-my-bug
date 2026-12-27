// Bind loans to variable indices, never to names. A nested declaration
// can hide a name without changing the storage a loan refers to.
#[derive(Clone, Copy, Default)]
enum Binding
{
    #[default]
    Local,
    Moved(usize),
    Pending,
    Loan
    {
        root: usize,
        mutable: bool,
    },
}

impl<'a> Compiler<'a>
{
    fn check_access(&self, i: usize, write: bool) -> CompileResult
    {
        if !self.safe
        {
            return Ok(());
        }
        let v = &self.variables[i];
        let name = v.name;
        match v.binding
        {
            Binding::Moved(mut next) =>
            {
                while let Binding::Moved(newer) = self.variables[next].binding
                {
                    next = newer;
                }
                let target = &self.variables[next];
                let to = target.name;
                if target.released || self.variables[next + 1..].iter().any(|v| v.name == to)
                {
                    return Err(format!(
                        "O001: '{name}' was moved. Use its value before the move."
                    ));
                }
                let preview = crate::diagnostics::corrected_line(self.source, self.peek(), to);
                return Err(format!("O001: '{name}' moved to '{to}'. Check the new owner '{to}'.\n              {preview}"));
            }
            Binding::Pending =>
            {
                return Err(format!(
                    "L002: '{name}' has no target. Initialize the pointer before using it."
                ))
            }
            Binding::Loan { mutable: false, .. } if write => return Err(format!(
                "B001: Cannot write through '{name}'. Use an exclusive borrow in a separate block."
            )),
            Binding::Loan { .. } => return Ok(()),
            Binding::Local => (),
        }
        for borrower in &self.variables[i + 1..]
        {
            if let Binding::Loan { root, mutable } = borrower.binding
            {
                if root == i && (mutable || write)
                {
                    let loan = borrower.name;
                    let place = self.lines.location(
                        self.file,
                        self.source,
                        self.tokens[borrower.declaration],
                    );
                    return Err(format!("B002: '{name}' is borrowed by '{loan}'. End the block containing '{loan}' first (borrow at {place})."));
                }
            }
        }
        Ok(())
    }

    // A declaration may move a buffer in the same block or borrow a
    // value already visible in this scope. No runtime reference objects.
    fn bind_pointer(&mut self, base: usize, shared: bool, pending: Option<usize>) -> CompileResult
    {
        let declaration = self.current;
        let alias = self.peek();
        if pending.is_none()
            && (!name(alias) || self.variables[base..].iter().any(|v| v.name == alias))
        {
            return Err("Invalid pointer name. Choose an unused identifier.".into());
        }
        self.current += 1;
        if shared && pending.is_none() && self.peek() == ";"
        {
            self.variables.push(Variable
            {
                allocation: None,
                name: alias,
                declaration,
                heap: true,
                read: false,
                writes: 0,
                released: false,
                binding: Binding::Pending,
            });
            return Ok(());
        }
        self.expect("=")?;
        let address = self.consume("&");
        let indirect = address && self.consume("*");
        let root = self.variable_offset()? / 4 - 1;
        let owner = &self.variables[root];
        let n = owner.name;
        if pending.is_some_and(|i| i < base || root >= i)
        {
            return Err(format!("L001: '{alias}' could outlive its target. Declare and initialize '{alias}' inside this block."));
        }
        if matches!(owner.binding, Binding::Loan { .. })
        {
            return Err("B003: Cannot transfer a borrowed pointer. Borrow directly from its original owner.".into());
        }
        self.check_access(root, !shared)?;
        if owner.released
        {
            return Err("M006: Use after free. Borrow the buffer before releasing it.".into());
        }
        if !matches!(owner.binding, Binding::Local)
        {
            return Err("B003: Cannot transfer a borrowed pointer. Borrow directly from its original owner.".into());
        }
        let binding = if !address && !shared
        {
            if !owner.heap
            {
                return Err(format!("O003: '{n}' is an integer. Use &{n} to borrow it."));
            }
            if root < base
            {
                return Err("O002: Move crosses a block boundary. Move within the declaring block or borrow here.".into());
            }
            self.variables[root].binding = Binding::Moved(self.variables.len());
            Binding::Local
        }
        else
        {
            if owner.heap && address && !indirect
            {
                return Err(format!(
                    "B004: Pointer to pointer unsupported. Use &*{n} to borrow the buffer."
                ));
            }
            if !owner.heap && (!address || indirect)
            {
                return Err(format!("O003: '{n}' is an integer. Use &{n} to borrow it."));
            }
            Binding::Loan
            {
                root,
                mutable: !shared,
            }
        };
        self.variables[root].read = true;
        let slot = self.variables[root].slot();
        self.current += 1;
        if let Some(i) = pending
        {
            self.variables[i].binding = binding;
        }
        else
        {
            self.variables.push(Variable
            {
                allocation: None,
                name: alias,
                declaration,
                read: false,
                writes: 0,
                heap: true,
                released: false,
                binding,
            });
            self.variables.last_mut().unwrap().allocation = Some(slot);
        }
        Ok(())
    }
}

impl Variable<'_>
{
    fn slot(&self) -> usize
    {
        self.allocation.unwrap_or(self.declaration)
    }
}
