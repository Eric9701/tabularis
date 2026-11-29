import {isTauri} from '@tauri-apps/api/core';
import type {PlatformEnvironment} from './capabilities';

export type TauriRuntimeProbe = () => boolean;

type HostWindow = Window & {
    __TABULARIS_HOST__?: unknown;
    __TABULARIS_EMBEDDED_HOST__?: unknown;
};

/**
 * A desktop host embeds this page in its own webview. That webview also
 * exposes the host app's Tauri IPC, and the host seals `window.isTauri` so
 * the page cannot clear it. The host therefore sets
 * `window.__TABULARIS_EMBEDDED_HOST__` before this script runs.
 */
export function isEmbeddedHostDocument(): boolean {
    if (typeof window === 'undefined') return false;
    const host = window as HostWindow;
    return Boolean(host.__TABULARIS_EMBEDDED_HOST__ || host.__TABULARIS_HOST__);
}

/** The single runtime-host check used when application composition selects adapters. */
export function detectPlatformEnvironment(probe: TauriRuntimeProbe = isTauri): PlatformEnvironment {
    if (isEmbeddedHostDocument()) return 'browser';
    return probe() ? 'tauri' : 'browser';
}
