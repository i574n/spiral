function spiral_array_index<T>(array: T[], index: number): T {
    if (!(index >= 0 && index < array.length)) throw new RangeError("array index " + index + " out of bounds for length " + array.length);
    return array[index];
}
function spiral_array_set<T>(array: T[], index: number, value: T): void {
    if (!(index >= 0 && index < array.length)) throw new RangeError("array index " + index + " out of bounds for length " + array.length);
    array[index] = value;
}
function method0(v0: Array<number>, v1: number): number {
    const v2: number = v0.length;
    const v3: number = (v1 + v2) | 0;
    const v4: number = (v3 - 11757) | 0;
    return v4;
}
export function main(): number {
    let xs_v0: Array<number> = [3, 5, 7, 11];
    let i_v1: number = 3;
    const v2: number = spiral_array_index(xs_v0, 0);
    const v3: number = spiral_array_index(xs_v0, 1);
    const v4: number = Math.imul(10, v3);
    const v5: number = (v2 + v4) | 0;
    const v6: number = spiral_array_index(xs_v0, 2);
    const v7: number = Math.imul(100, v6);
    const v8: number = (v5 + v7) | 0;
    const v9: number = spiral_array_index(xs_v0, i_v1);
    const v10: number = Math.imul(1000, v9);
    let weighted_v11: number = (v8 + v10) | 0;
    return method0(xs_v0, weighted_v11);
}
process.exitCode = main();
