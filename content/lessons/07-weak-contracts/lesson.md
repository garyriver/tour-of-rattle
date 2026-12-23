A verified build guarantees **only what the contract states**. If a specification is too weak, a buggy implementation can pass verification!

Consider computing change at a checkout counter (`paid - price`):

- **Weak contract**: `ensures { result ≤ paid }`
  - Returning `0` every time keeps all the customer's change—yet `0 ≤ paid` is **mathematically true**!
- **Exact contract**: `ensures { result ≡ paid - price }` (under `requires { price ≤ paid }`)
  - Pins down the unique answer `paid - price`. Returning `0` now fails whenever `paid > price`.

### The Rattle Rule of Thumb

> Cover every case of `result` and `.new`, then **break the function body on purpose** and confirm that the build refuses it.
