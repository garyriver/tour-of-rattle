A `requires` clause states what **every caller** must prove before invoking a function:

```rattle
pub fn at_checked(items: &[u8], index: usize) -> u8
    requires { index < length items.now }
    ensures { get_elem? items.now index ≡ Some result }
{
    items[index]
}
```

### Zero Runtime Cost

1. Inside `at_checked`, the body writes `items[index]` directly. Its bounds obligation (`index < length items.now`) holds immediately from `known.requires`, so the compiled x86-64 code emits a **single memory load with no bounds branch**.
2. At every call site, Rattle generates a `*-requires` goal forcing the caller to prove `index` is in bounds.
3. Notice `ghost { from native.List use get_elem? };`—this imports an AnTT function into scope for contract clauses without affecting runtime code.
