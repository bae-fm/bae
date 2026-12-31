// Fails with both values unless `is` is `wanted`.
export function equal(is, wanted) {
  const [got, expected] = [is, wanted].map((value) => JSON.stringify(value));
  if (got !== expected) throw new Error(`got ${got}, and not ${expected}`);
}
