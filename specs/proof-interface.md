# M0 proof interface

The long-term checker interface is:

```text
check_certificate(env, program, spec, cert) = true
    -> ProgramCorrect(env, program, spec)
```

M0 freezes only the data shapes needed by the first theorem:

```text
ProgramCorrect(env, program, spec) :=
    WellTyped(env, program)
  ∧ OwnershipSafe(env, program)
  ∧ BorrowSafe(env, program)
  ∧ EffectSafe(env, program)
  ∧ Satisfies(env, program, spec)
```

M0 theorem:

```text
WellTyped(program) ∧ Executes(program, trace)
    -> NoDoubleDelete(trace)
```

The theorem is about an abstract transition system formalized in AnTT. The Rust
interpreter is an executable model of the same rules, not the proof itself.
