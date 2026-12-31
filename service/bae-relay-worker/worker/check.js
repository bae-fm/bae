// The checks of signatures and attestations, which the WebAssembly module does
// (src/lib.rs states the calls).
import module from "./bae_relay_worker.wasm";
import {
  DEVELOPMENT_APP,
  OTHER_APP,
  PHONE_NOT_VERIFIED,
  WRONG_ATTESTATION,
  WRONG_SIGNATURE,
} from "./messages.js";

// The module's instance. A trap leaves its memory unusable, so the next check
// starts a new one.
let exports = null;

const encoder = new TextEncoder();
const decoder = new TextDecoder();

const REASONS = {
  signature: WRONG_SIGNATURE,
  attestation: WRONG_ATTESTATION,
  otherApp: OTHER_APP,
  developmentApp: DEVELOPMENT_APP,
  phoneNotVerified: PHONE_NOT_VERIFIED,
};

// Do the check `asked`. The answer has `refused`, the reason's code, or what the
// module says of a check that passed. Bytes cross as hexadecimal text.
export function check(asked) {
  exports ??= new WebAssembly.Instance(module, {}).exports;
  try {
    const input = encoder.encode(JSON.stringify(asked));
    const to = exports.bae_input(input.length);
    new Uint8Array(exports.memory.buffer, to, input.length).set(input);
    const at = exports.bae_check();
    const output = new Uint8Array(exports.memory.buffer, at, exports.bae_output_length());
    const answer = JSON.parse(decoder.decode(output));
    if (answer.refused !== undefined) {
      console.warn(answer.refused.why);
      return { refused: REASONS[answer.refused.reason] };
    }
    return answer;
  } catch (error) {
    exports = null;
    throw error;
  }
}
