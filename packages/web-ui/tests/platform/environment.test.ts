import {isTauri} from '@tauri-apps/api/core';
import {describe, expect, it, vi} from 'vitest';
import {detectPlatformEnvironment, isEmbeddedHostDocument} from '@/platform/environment';

describe('detectPlatformEnvironment', () => {
    it('uses the centralized Tauri runtime probe', () => {
        const tauriProbe = vi.fn().mockReturnValue(true);
        const browserProbe = vi.fn().mockReturnValue(false);

        expect(detectPlatformEnvironment(tauriProbe)).toBe('tauri');
        expect(detectPlatformEnvironment(browserProbe)).toBe('browser');
        expect(tauriProbe).toHaveBeenCalledOnce();
        expect(browserProbe).toHaveBeenCalledOnce();
    });

    it('uses the browser runtime when a desktop host injected its bridge', () => {
        const hostWindow = window as Window & {
            __TABULARIS_HOST__?: unknown;
            __TABULARIS_EMBEDDED_HOST__?: unknown;
        };
        hostWindow.__TABULARIS_EMBEDDED_HOST__ = true;
        try {
            expect(isEmbeddedHostDocument()).toBe(true);
            expect(detectPlatformEnvironment(() => true)).toBe('browser');
        } finally {
            delete hostWindow.__TABULARIS_EMBEDDED_HOST__;
        }

        hostWindow.__TABULARIS_HOST__ = {};
        try {
            expect(isEmbeddedHostDocument()).toBe(true);
            expect(detectPlatformEnvironment(() => true)).toBe('browser');
        } finally {
            delete hostWindow.__TABULARIS_HOST__;
        }
    });

    it('uses the Tauri API as its default runtime probe', () => {
        vi.mocked(isTauri).mockReturnValueOnce(false);

        expect(detectPlatformEnvironment()).toBe('browser');
        expect(isTauri).toHaveBeenCalledOnce();
    });
});
