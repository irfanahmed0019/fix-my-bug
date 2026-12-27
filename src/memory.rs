// One static slot per declaration is sufficient for FMB's single, nonrecursive main.
// The heap allocation itself is created on every entry to the declaration.
impl<'a> Compiler<'a>
{
    fn allocate(&mut self, base: usize) -> CompileResult
    {
        let id = self.current;
        let owner = self.peek();
        if !name(owner) || self.variables[base..].iter().any(|v| v.name == owner)
        {
            return Err("Invalid owner name. Choose a new local variable name.".into());
        }
        self.current += 1;
        self.expect("=")?;
        let single = self.consume("malloc");
        if !single && !self.consume("calloc")
        {
            return Err(
                "M001: Cannot copy an owner. Allocate a new buffer or copy one element using p[0]."
                    .into(),
            );
        }
        self.expect("(")?;
        if single
        {
            emit!(self, "mov eax,1");
        }
        else
        {
            self.expression(1, 0)?;
            self.expect(",")?;
        }
        self.expect("sizeof")?;
        self.expect("(")?;
        self.expect("int")?;
        self.expect(")")?;
        self.expect(")")?;
        let invalid = self.panic_label(
            id,
            "Invalid buffer length",
            "Use a positive number of integers.",
        );
        let failed = self.panic_label(id, "Allocation failed", "Request a smaller buffer.");
        writeln!(
            self.data,
            ".bss\n.balign 8\n.ptr{id}: .zero 8\n.len{id}: .zero 4\n.section .rodata"
        )
        .unwrap();
        emit!(self,"test eax,eax\njle .fail{invalid}\nmov [rip+.len{id}],eax\nmov edi,eax\nmov esi,4\ncall calloc@PLT\ntest rax,rax\njz .fail{failed}\nmov [rip+.ptr{id}],rax");
        self.owners.push(id);
        self.variables.push(Variable
        {
            name: owner,
            declaration: id,
            read: false,
            writes: 0,
            allocation: None,
            binding: Binding::Local,
            heap: true,
            released: false,
        });
        Ok(())
    }

    fn release_slot(&mut self, id: usize)
    {
        let skip = self.label();
        emit!(self,"mov rdi,[rip+.ptr{id}]\ntest rdi,rdi\njz .L{skip}\nmov QWORD PTR [rip+.ptr{id}],0\ncall free@PLT\n.L{skip}:");
    }

    fn cleanup(&mut self, base: usize)
    {
        for i in (base..self.variables.len()).rev()
        {
            let var = &self.variables[i];
            if var.heap && !var.released && matches!(var.binding, Binding::Local)
            {
                self.release_slot(var.slot());
            }
        }
    }

    fn explicit_free(&mut self, base: usize) -> CompileResult
    {
        self.expect("(")?;
        let i = self.variable_offset()? / 4 - 1;
        let var = &self.variables[i];
        if matches!(var.binding, Binding::Loan { .. })
        {
            return Err("B005: Cannot free a borrow. Only the owner can release memory.".into());
        }
        self.check_access(i, true)?;
        if !var.heap
        {
            return Err(
                "M002: This value is not a heap buffer. Remove free() for ordinary integers."
                    .into(),
            );
        }
        if i < base
        {
            return Err(
                "M003: Owner belongs to another block. Let FMB release it in its declaring block."
                    .into(),
            );
        }
        if var.released
        {
            return Err("M004: Double free. Delete this second free() call.".into());
        }
        self.release_slot(var.slot());
        self.variables[i].released = true;
        self.current += 1;
        self.expect(")")?;
        self.expect(";")
    }

    // Return an element address in rdx. Unsigned comparison also rejects negative indices.
    fn element(&mut self, i: usize, depth: usize, single: bool) -> CompileResult
    {
        let index = self.current;
        let var = &self.variables[i];
        if !var.heap
        {
            return Err(
                "M005: Cannot index an integer. Use a buffer allocated with calloc.".into(),
            );
        }
        if var.released
        {
            return Err("M006: Use after free. Move this access before free() or let FMB free the buffer automatically.".into());
        }
        let root = match var.binding
        {
            Binding::Loan { root, .. } => root,
            _ => i,
        };
        let id = self.variables[root].slot();
        if !self.variables[root].heap
        {
            self.current += 1;
            if !single
            {
                self.expect("[")?;
                self.expect("0")?;
                self.expect("]")?;
            }
            let offset = 4 * (root + 1);
            emit!(self, "lea rdx,[rbp-{offset}]");
            return Ok(());
        }
        self.current += 1;
        if single
        {
            emit!(self, "xor eax,eax");
        }
        else
        {
            if !self.consume("[")
            {
                self.current -= 1;
                return Err(
                    "M007: A buffer needs an index. Use p[0] or *p to access its first integer."
                        .into(),
                );
            }
            self.expression(1, depth + 1)?;
            self.expect("]")?;
        }
        let fail = self.panic_label(
            index,
            "Buffer index out of bounds",
            "Use an index from zero through length minus one.",
        );
        emit!(
            self,
            "cmp eax,[rip+.len{id}]\njae .fail{fail}\nmov rdx,[rip+.ptr{id}]\nlea rdx,[rdx+rax*4]"
        );
        Ok(())
    }
}
