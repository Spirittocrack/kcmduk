// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
import { resolve } from "node:path";

/** Optional corpus/migration inputs are always explicit; no machine defaults. */
export function requiredPath(name: string): string {
    const value = process.env[name];
    if (!value) throw new Error(`set ${name} to the reviewed input directory`);
    return resolve(value);
}
