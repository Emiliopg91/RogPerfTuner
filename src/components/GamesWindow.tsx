import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

import { BackendClient } from "@/utils/backend/client";
import { OpenGameConfig } from "@/utils/backend/models";
import GamesView from "@/components/GamesView";
import GameConfigView from "@/components/GameConfigView";

/// Games window: the list of games, or the configuration of one of them.
export default function GamesWindow() {
    const [game, setGame] = useState<OpenGameConfig | null>(null);
    // The list is skipped when the window was opened for a given game
    const [showList, setShowList] = useState(false);

    useEffect(() => {
        let requested = false;
        const takeGame = async () => {
            const pending = await BackendClient.takePendingGame();
            if (pending) {
                requested = true;
                setGame(pending);
            }
        };
        // `listen` is used directly to know when it's registered, so no request is lost in between
        const unlisten = listen("open_game_config", () => {
            takeGame().catch(console.error);
        });
        unlisten
            .catch(console.error)
            .then(takeGame)
            .then(() => setShowList(!requested))
            .catch((e) => {
                console.error(e);
                setShowList(true);
            });
        return () => {
            unlisten.then((fn) => fn()).catch(console.error);
        };
    }, []);

    if (game) {
        return (
            <GameConfigView
                key={game.id}
                id={game.id}
                firstRun={game.first_run}
                onClose={() => {
                    if (showList) {
                        setGame(null);
                    } else {
                        getCurrentWindow().destroy().catch(console.error);
                    }
                }}
            />
        );
    }
    return showList ? (
        <GamesView onEdit={(id) => setGame({ id, first_run: false })} />
    ) : null;
}
