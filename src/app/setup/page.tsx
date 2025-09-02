"use client"

import { LoadingScreen } from "@/components/loading-screen"
import { SetupPage } from "@/components/setup-page"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ErrorBoundary } from "@/components/ui/error-boundary"
import { ErrorModal } from "@/components/ui/error-modal"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { useMachine } from "@xstate/react"
import { z } from "zod"
import { setupMachine } from "./machines/setup.machine"

function normalizeSetupStepError(step: SetupStep | null): {
	message: string
	code?: string
	timestamp?: string
	stack?: string
	context?: Record<string, any>
	requestId?: string
} | undefined {
	if (!step) return undefined
	let message = "Unknown error"
	const err = step.error as any
	if (!err) {
		message = `${step.title}: Unknown error`
	} else if (typeof err === "string") {
		message = `${step.title}: ${err}`
	} else if (typeof err === "object") {
		if (typeof err.Error === "string") message = `${step.title}: ${err.Error}`
		else if (err.Json !== undefined) message = `${step.title}: ${(() => { try { return JSON.stringify(err.Json) } catch { return "Unknown error" } })()}`
	}
	return {
		message,
		timestamp: new Date().toISOString(),
		context: { step },
	}
}

export default function Home() {
	const [state, send] = useMachine(setupMachine)

	const tauriUnavailable = state.matches("noTauri")
	const currentState = state.context.currentStep
	const steps = state.context.steps

	if (tauriUnavailable) {
		return (
			<div className="min-h-screen w-screen bg-background overflow-y-auto p-4 flex flex-col items-center justify-center text-center">
				<div>
					<h1 className="text-2xl font-bold">You are not running the app on the desktop application.</h1>
					<p className="text-sm text-muted-foreground mt-2">
						Please, open the app on the desktop application in order to use the full features.
					</p>
				</div>
			</div>
		)
	}

	return (
		<ErrorBoundary>
			<div className="min-h-screen w-screen bg-background overflow-y-auto">
				{currentState === null && <LoadingScreen />}
				{currentState !== null && <SetupPage steps={steps} currentState={currentState} onRetry={() => send({ type: "RETRY" })} />}

				{state.matches("authFlow") && (
					<div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
						<div className="w-full max-w-sm">
							<Card>
								<CardHeader className="pb-3">
									<CardTitle className="text-base">Enter Credentials</CardTitle>
									<CardDescription className="text-xs">Provide your API key and server URL to continue.</CardDescription>
								</CardHeader>
								<CardContent>
									<form
										onSubmit={(e) => {
											e.preventDefault()
											const formData = new FormData(e.target as HTMLFormElement)
											const parsed = z.object({ apiKey: z.string().min(10).max(32), url: z.url() }).safeParse({ apiKey: formData.get("apiKey"), url: formData.get("url") })
											console.debug("[page] AUTH_SUBMIT PARSED DATA", parsed)
											if (!parsed.success) return

											console.debug("[page] AUTH_SUBMIT", parsed.data)
											send({ type: "AUTH_SUBMIT", apiKey: parsed.data.apiKey, url: parsed.data.url.toString() })
										}}
										className="space-y-3"
									>
										<div className="space-y-1.5">
											<Label htmlFor="apiKey">API Key</Label>
											<Input
												id="apiKey"
												defaultValue=""
												onChange={(e) => send({ type: "AUTH_UPDATE_FIELD", field: "apiKey", value: e.target.value })}
												required
											/>
										</div>
										<div className="space-y-1.5">
											<Label htmlFor="url">Server URL</Label>
											<Input
												id="url"
												defaultValue=""
												onChange={(e) => send({ type: "AUTH_UPDATE_FIELD", field: "url", value: e.target.value })}
												placeholder="https://..."
											/>
										</div>
										<div className="flex justify-end gap-2 pt-2">
											<Button type="button" variant="ghost" onClick={() => send({ type: "AUTH_CANCEL" })}>Cancel</Button>
											<Button type="submit">Save & Retry</Button>
										</div>
									</form>
								</CardContent>
							</Card>
						</div>
					</div>
				)}

				<ErrorModal
					isOpen={state.matches("errorModal")}
					onClose={() => send({ type: "CLOSE_ERROR" })}
					onRetry={() => send({ type: "RETRY" })}
					title="Setup Error"
					description="An error occurred during setup."
					error={normalizeSetupStepError(state.context.error)}
					severity="error"
				/>
			</div>
		</ErrorBoundary>
	)
}
