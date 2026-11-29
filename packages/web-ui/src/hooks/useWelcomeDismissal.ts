import {useCallback, useState} from 'react';
import {persistWebWelcomeDismissal, readWebWelcomeDismissal} from '@/utils/communityWelcome';
import {usePlatformCapabilities} from './usePlatformCapabilities';
import {useSettings} from './useSettings';
import {useWebSession} from './useWebSession';

/** Web dismissal must not require permission to edit the server's configuration. */
export function useWelcomeDismissal() {
    const {negotiation} = usePlatformCapabilities();
    const {settings, updateSetting} = useSettings();
    const embedded = useWebSession()?.embeddedHost === true;
    const browser = negotiation.environment === 'browser';
    const [locallyDismissed, setLocallyDismissed] = useState(
        () => browser && readWebWelcomeDismissal(),
    );
    const dismiss = useCallback(() => {
        if (browser) persistWebWelcomeDismissal();
        else void updateSetting('showWelcome', false);
        setLocallyDismissed(true);
    }, [browser, updateSetting]);

    return {dismissed: embedded || locallyDismissed || settings.showWelcome === false, dismiss};
}
