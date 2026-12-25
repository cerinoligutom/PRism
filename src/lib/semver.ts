const byNumber = new Intl.Collator("en", { numeric: true });

/** Below zero when `a` is older. 2.1.0-alpha.2 is newer than 2.1.0-alpha.1 and older than 2.1.0. */
export function compareVersions(a: string, b: string): number {
  const [left, right] = [parts(a), parts(b)];
  const release = byNumber.compare(left.release, right.release);
  if (release !== 0 || left.pre === right.pre) return release;
  if (left.pre === "") return 1;
  if (right.pre === "") return -1;
  return byNumber.compare(left.pre, right.pre);
}

function parts(version: string): { readonly release: string; readonly pre: string } {
  const [name = ""] = version.split("+");
  const [release = "", ...pre] = name.split("-");
  return { release, pre: pre.join("-") };
}
