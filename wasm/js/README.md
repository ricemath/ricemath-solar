# @ricemath/solar

Solar position (SPA), irradiance, transposition, incidence angle modifier, tracker and PV module
temperature models of the Rust crate `ricemath-solar`, compiled to one WebAssembly module with a small
ES module wrapper. The wrapper computes nothing: every value comes from the WebAssembly module. The
package has no dependencies and needs Node 22 or later (or a browser with WebAssembly).

```sh
npm install @ricemath/solar
```

```js
import {load} from "@ricemath/solar";

// With no argument, load() reads the solar.wasm file shipped in the package.
const solar = await load();
console.log(solar.version);
console.log(solar.f64.julianDay(2000, 1, 1.5));
const site = {latitude: 39.742, longitude: -105.178, elevation: 1830.14,
  pressure: 820, temperature: 11, atmospheric_refraction: 0.5667};
console.log(solar.f64.solarPosition(2452930.312847, 67, site).zenith);
```

`load(bytes)` still takes an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module`.
The functions, arguments, units and errors are described in
[docs/wasm.md](https://github.com/ricemath/ricemath-solar-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
