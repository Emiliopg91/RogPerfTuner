//Auto generated file, do not edit manually

import { invoke, InvokeArgs } from "@tauri-apps/api/core";

import { AppState, Bootstrap, FanCurveData, FanCurves, GameConfigDetails, GameConfigEntry, GameListItem, GameSuggestion, OpenGameConfig } from "./models";

export class BackendClient {

    private static DONT_LOG_COMMANDS: string[] = [];

	// From src-tauri/src/commands.rs:260
	public static answerDeckyInstall(accept: boolean): Promise<void> {
	  return BackendClient.inner_invoke("answer_decky_install", { accept }); 
	}
	

	// From src-tauri/src/commands.rs:31
	public static getBootstrap(): Promise<Bootstrap> {
	  return BackendClient.inner_invoke("get_bootstrap"); 
	}
	

	// From src-tauri/src/commands.rs:276
	public static getFanCurves(): Promise<FanCurves> {
	  return BackendClient.inner_invoke("get_fan_curves"); 
	}
	

	// From src-tauri/src/commands.rs:192
	public static getGameConfig(id: number): Promise<GameConfigDetails> {
	  return BackendClient.inner_invoke("get_game_config", { id }); 
	}
	

	// From src-tauri/src/commands.rs:217
	public static getGameSuggestion(id: number): Promise<GameSuggestion | null> {
	  return BackendClient.inner_invoke("get_game_suggestion", { id }); 
	}
	

	// From src-tauri/src/commands.rs:172
	public static getGames(): Promise<GameListItem[]> {
	  return BackendClient.inner_invoke("get_games"); 
	}
	

	// From src-tauri/src/commands.rs:58
	public static getState(): Promise<AppState> {
	  return BackendClient.inner_invoke("get_state"); 
	}
	

	// From src-tauri/src/commands.rs:319
	public static hideWindow(): Promise<void> {
	  return BackendClient.inner_invoke("hide_window"); 
	}
	

	// From src-tauri/src/commands.rs:246
	public static launchGame(id: number): Promise<void> {
	  return BackendClient.inner_invoke("launch_game", { id }); 
	}
	

	// From src-tauri/src/commands.rs:329
	public static openFansWindow(): Promise<void> {
	  return BackendClient.inner_invoke("open_fans_window"); 
	}
	

	// From src-tauri/src/commands.rs:324
	public static openGamesWindow(): Promise<void> {
	  return BackendClient.inner_invoke("open_games_window"); 
	}
	

	// From src-tauri/src/commands.rs:339
	public static quit(): Promise<void> {
	  return BackendClient.inner_invoke("quit"); 
	}
	

	// From src-tauri/src/commands.rs:310
	public static saveFanCurves(curves: Record<string, Record<string, FanCurveData>>): Promise<void> {
	  return BackendClient.inner_invoke("save_fan_curves", { curves }); 
	}
	

	// From src-tauri/src/commands.rs:232
	public static saveGameConfig(id: number, entry: GameConfigEntry, launch: boolean): Promise<void> {
	  return BackendClient.inner_invoke("save_game_config", { id, entry, launch }); 
	}
	

	// From src-tauri/src/commands.rs:158
	public static setAutostart(enabled: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_autostart", { enabled }); 
	}
	

	// From src-tauri/src/commands.rs:153
	public static setBootSound(enabled: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_boot_sound", { enabled }); 
	}
	

	// From src-tauri/src/commands.rs:136
	public static setBrightness(brightness: number): Promise<void> {
	  return BackendClient.inner_invoke("set_brightness", { brightness }); 
	}
	

	// From src-tauri/src/commands.rs:147
	public static setChargeLimit(limit: number): Promise<void> {
	  return BackendClient.inner_invoke("set_charge_limit", { limit }); 
	}
	

	// From src-tauri/src/commands.rs:142
	public static setColor(color: string): Promise<void> {
	  return BackendClient.inner_invoke("set_color", { color }); 
	}
	

	// From src-tauri/src/commands.rs:131
	public static setEffect(effect: string): Promise<void> {
	  return BackendClient.inner_invoke("set_effect", { effect }); 
	}
	

	// From src-tauri/src/commands.rs:97
	public static setProfile(profile: string): Promise<void> {
	  return BackendClient.inner_invoke("set_profile", { profile }); 
	}
	

	// From src-tauri/src/commands.rs:109
	public static setScheduler(scheduler: string): Promise<void> {
	  return BackendClient.inner_invoke("set_scheduler", { scheduler }); 
	}
	

	// From src-tauri/src/commands.rs:120
	public static setSsdScheduler(scheduler: string): Promise<void> {
	  return BackendClient.inner_invoke("set_ssd_scheduler", { scheduler }); 
	}
	

	// From src-tauri/src/commands.rs:163
	public static setStartMinimized(enabled: boolean): Promise<void> {
	  return BackendClient.inner_invoke("set_start_minimized", { enabled }); 
	}
	

	// From src-tauri/src/commands.rs:43
	public static submitPassword(password: string): Promise<boolean> {
	  return BackendClient.inner_invoke("submit_password", { password }); 
	}
	

	// From src-tauri/src/commands.rs:334
	public static takePendingGame(): Promise<OpenGameConfig | null> {
	  return BackendClient.inner_invoke("take_pending_game"); 
	}
	

  
	private static inner_invoke<R>(method: string, payload?: InvokeArgs): Promise<R> {
		return new Promise<R>((resolve,reject)=>{
			const do_log = !BackendClient.DONT_LOG_COMMANDS.includes(method);
			if(do_log) {
				console.debug("Invoking command '"+method+"', payload: ", payload);
			}
			invoke<R>(method, payload).then((response)=>{
				if(do_log) {
					console.debug("Finished command '"+method+"', response: ", response);
				}
				resolve(response);
			}).catch((err) =>{
				if(do_log) {
					console.debug("Failed command '"+method+"', reason: ", err);
				}
				reject(err);
			});
		});
	}
}