import { useEffect, useState } from "react";
import { Box, Button, CircularProgress, Typography } from "@mui/material";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { BackendClient } from "@/utils/backend/client";
import { Bootstrap, InitStatus } from "@/utils/backend/models";
import { I18nContext, buildTranslator } from "@/context/I18nContext";
import PasswordView from "@/components/PasswordView";
import MainView from "@/components/MainView";
import GamesWindow from "@/components/GamesWindow";
import FanCurveView from "@/components/FanCurveView";

/// View of each window, by label (`src-tauri/src/windows.rs`)
function WindowView() {
    switch (getCurrentWindow().label) {
        case "games":
            return <GamesWindow />;
        case "fans":
            return <FanCurveView />;
        default:
            return <MainView />;
    }
}

/// Root component: waits for the backend initialization and shows the matching view.
export default function App() {
    const [bootstrap, setBootstrap] = useState<Bootstrap | null>(null);
    const [status, setStatus] = useState<InitStatus>(InitStatus.Loading);

    useEffect(() => {
        let updated = false;
        // `listen` is used directly to know when it's registered: a status change between reading the
        // bootstrap and listening would be lost
        const unlisten = listen<InitStatus>("status_changed", (event) => {
            updated = true;
            setStatus(event.payload);
        });
        unlisten
            .catch(console.error)
            .then(() => BackendClient.getBootstrap())
            .then((b) => {
                setBootstrap(b);
                // Events are newer than the bootstrap
                if (!updated) {
                    setStatus(b.status);
                }
                document.documentElement.lang = b.language;
            })
            .catch(console.error);
        return () => {
            unlisten.then((fn) => fn()).catch(console.error);
        };
    }, []);

    if (!bootstrap) {
        return null;
    }

    const t = buildTranslator(bootstrap.translations);
    let content;
    switch (status) {
        case InitStatus.Password:
            content = <PasswordView />;
            break;
        case InitStatus.MissingModule:
            content = (
                <Box sx={{ p: 4, textAlign: "center" }}>
                    <Typography variant="h6" gutterBottom>
                        Missing module
                    </Typography>
                    <Typography gutterBottom>
                        Required Asus-Armoury module not loaded in kernel.
                    </Typography>
                    <Button onClick={() => BackendClient.quit()}>
                        {t("close")}
                    </Button>
                </Box>
            );
            break;
        case InitStatus.Ready:
            content = <WindowView />;
            break;
        default:
            content = (
                <Box
                    sx={{
                        display: "flex",
                        flexDirection: "column",
                        alignItems: "center",
                        gap: 2,
                        pt: 12,
                    }}
                >
                    <img src="/icon.svg" width={120} alt="" />
                    <CircularProgress />
                    <Typography>{t("initializing")}</Typography>
                </Box>
            );
    }

    return <I18nContext.Provider value={t}>{content}</I18nContext.Provider>;
}
