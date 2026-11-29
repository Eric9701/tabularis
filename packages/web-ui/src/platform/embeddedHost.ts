import {webPath} from '@/utils/webBasePath';
import {buildEditorRoute} from '@/routing';
import type {TabularisClient} from '@/api/client';
import {
    BrowserPlatformCapabilities,
} from '@/platform/browserCapabilities';
import type {
    ChooseSaveTargetOptions,
    ChooseServerPathOptions,
    ChosenSaveTarget,
    OpenConnectionRouteRequest,
    OpenRouteRequest,
    PlatformCapabilityNegotiation,
} from '@/platform/capabilities';
import {createPlatformCapabilityNegotiation} from '@/platform/capabilities';

export interface TabularisHostBridge {
    pickFile(options?: {title?: string}): Promise<string | null>;
    saveFile(options?: {title?: string; suggestedName?: string}): Promise<string | null>;
    pickDir(options?: {title?: string}): Promise<string | null>;
    revealPath(path: string): Promise<void>;
    sendToChat(payload: Record<string, unknown>): Promise<void>;
}

type HostWindow = Window & {__TABULARIS_HOST__?: TabularisHostBridge};

export function tabularisHost(): TabularisHostBridge | null {
    if (typeof window === 'undefined') return null;
    return (window as HostWindow).__TABULARIS_HOST__ ?? null;
}

export function mapHostLocale(locale: string): string {
    const value = locale.trim();
    if (value === 'fil') return 'tl';
    const supported = new Set([
        'en',
        'it',
        'es',
        'zh',
        'zh-TW',
        'fr',
        'de',
        'ja',
        'ru',
        'ko',
        'tl',
        'pt-BR',
        'vi',
    ]);
    return supported.has(value) ? value : 'en';
}

function hostNegotiation(): PlatformCapabilityNegotiation {
    const base = createPlatformCapabilityNegotiation('browser', {
        chooseInputFile: {supported: true, adaptation: 'native'},
        chooseSaveTarget: {supported: true, adaptation: 'native'},
        chooseServerPath: {supported: true, adaptation: 'native'},
        confirm: {supported: true, adaptation: 'adapted'},
        showMessage: {supported: true, adaptation: 'adapted'},
        readClipboard: {supported: true, adaptation: 'adapted'},
        writeClipboard: {supported: true, adaptation: 'adapted'},
        downloadFile: {supported: true, adaptation: 'adapted'},
        openExternalUrl: {supported: true, adaptation: 'adapted'},
        notify: {supported: true, adaptation: 'adapted'},
        openRoute: {supported: true, adaptation: 'adapted'},
        closeRoute: {supported: true, adaptation: 'adapted'},
        requestAttention: {supported: true, adaptation: 'adapted'},
        restartApplication: {
            supported: false,
            adaptation: 'unsupported',
            reason: 'The desktop host restarts Tabularis',
        },
        openStorageLocation: {supported: true, adaptation: 'native'},
        linkLocalFolders: {supported: true, adaptation: 'native'},
    });
    return base;
}

/** Browser capabilities with native file dialogs delegated to the desktop host. */
export class EmbeddedHostCapabilities extends BrowserPlatformCapabilities {
    override readonly negotiation = hostNegotiation();

    constructor(client: TabularisClient) {
        super(client, undefined, true);
    }

    override chooseSaveTarget(
        options: ChooseSaveTargetOptions = {},
    ): Promise<ChosenSaveTarget | null> {
        const host = tabularisHost();
        if (!host) return super.chooseSaveTarget(options);
        return host
            .saveFile({title: options.title, suggestedName: options.suggestedName})
            .then((path) => (path ? {reference: path} : null));
    }

    override chooseServerPath(options: ChooseServerPathOptions): Promise<ChosenSaveTarget | null> {
        const host = tabularisHost();
        if (!host) return super.chooseServerPath(options);
        const pick = options.kind === 'directory' ? host.pickDir({title: options.title}) : host.pickFile({title: options.title});
        return pick.then((path) => (path ? {reference: path} : null));
    }

    override openStorageLocation(): Promise<void> {
        const host = tabularisHost();
        if (!host) return super.openStorageLocation();
        return host.revealPath('');
    }

    override async openRoute(request: OpenRouteRequest): Promise<void> {
        window.location.assign(webPath(request.route));
    }

    override async openConnectionRoute(request: OpenConnectionRouteRequest): Promise<void> {
        await this.openRoute({
            route: buildEditorRoute(request.connectionId),
            target: 'current',
        });
    }
}
