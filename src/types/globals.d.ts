import type * as app from '@tauri-apps/api';
import { Event } from '@tauri-apps/api/event';
import { SetupSteps } from './steps';
declare global {
	interface Window {
		__TAURI__: typeof app;
	}

	export interface SetupStep {
		step: SetupSteps;
		title: string;
		description: string;
		is_running: boolean;
		is_completed: boolean;
		is_failed: boolean;
		error: string | { Error?: string; Json?: any } | null;
		result: any;
		/* This is exclusive to the frontend, backend WILL NOT have this field. */
		/* Should have a custom type as arg for the action */
		action?: {
			type: "runOnLoad" | "runOnClick";
			action: (arg?: any) => void;
		};
	}

	export type SetupEvents = Event<SetupStep>


	namespace Authentication {
		interface AuthenticationState {
			api_key: string;
			url: string;
			is_authenticated: boolean;
			is_access_granted: boolean;
			is_connected: boolean;
			error: string | { Error?: string; Json?: any } | null;
		}
	}
}

export { };

