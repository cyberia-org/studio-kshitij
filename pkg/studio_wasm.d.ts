/* tslint:disable */
/* eslint-disable */

export class StudioWasm {
    free(): void;
    [Symbol.dispose](): void;
    estimate_discount_inr(service_id: number, hours: number, include_engineer: boolean, include_mastering: boolean): number;
    estimate_summary(service_id: number, hours: number, include_engineer: boolean, include_mastering: boolean): string;
    estimate_total_inr(service_id: number, hours: number, include_engineer: boolean, include_mastering: boolean): number;
    is_open_ist(ist_minutes: number): boolean;
    constructor();
    spectrum_bars(t_sec: number, preset_id: number, bars: number): Float64Array;
    status_label_ist(ist_minutes: number): string;
    waveform_points(t_sec: number, preset_id: number, points: number): Float64Array;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_studiowasm_free: (a: number, b: number) => void;
    readonly studiowasm_estimate_discount_inr: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly studiowasm_estimate_summary: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly studiowasm_estimate_total_inr: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly studiowasm_is_open_ist: (a: number, b: number) => number;
    readonly studiowasm_new: () => number;
    readonly studiowasm_spectrum_bars: (a: number, b: number, c: number, d: number) => [number, number];
    readonly studiowasm_status_label_ist: (a: number, b: number) => [number, number];
    readonly studiowasm_waveform_points: (a: number, b: number, c: number, d: number) => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
