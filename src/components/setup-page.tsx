"use client"

import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { SetupSteps } from "@/types/steps"
import { AnimatePresence, motion } from "framer-motion"
import { AlertTriangle, CheckCircle, Circle, Loader2 } from "lucide-react"

interface SetupPageProps {
	steps: SetupStep[]
	currentState: SetupStep
	onRetry: () => void
}

const PreDefinedSteps: SetupStep[] = [
	{
		step: SetupSteps.SetupStarted,
		title: "Setup Started",
		description: "Setup has started",
		is_running: false,
		is_completed: false,
		is_failed: false,
		error: null,
		result: null,
	},
	{
		step: SetupSteps.CheckIfReaderIsConnectedAndSupported,
		title: "Verifying Reader",
		description: "Verifying if the reader is connected and supported. If the reader is not connected, the app will not work.",
		is_running: false,
		is_completed: false,
		is_failed: false,
		error: null,
		result: null,
	},
	{
		step: SetupSteps.CheckUserIsAuthenticated,
		title: "User Authentication",
		description: "Verifying if the user is authenticated. If the user is not authenticated, the app will not work.",
		is_running: false,
		is_completed: false,
		is_failed: false,
		error: null,
		result: null,
	},
	{
		step: SetupSteps.CheckIfUserHasAccessToTheApp,
		title: "User Access Verification",
		description: "Verifying if the user has access to the app. If the user does not have access, the app will not work.",
		is_running: false,
		is_completed: false,
		is_failed: false,
		error: null,
		result: null,
	},
	{
		step: SetupSteps.ConnectToWebApp,
		title: "Connecting to Web App",
		description: "Connecting to the web app. If the connection is not successful, the app will not work.",
		is_running: false,
		is_completed: false,
		is_failed: false,
		error: null,
		result: null,
	},
	{
		step: SetupSteps.Complete,
		title: "Setup Complete",
		description: "Setup complete. The app is now ready to use.",
		is_running: false,
		is_completed: false,
		is_failed: false,
		error: null,
		result: null,
	},
]

export function SetupPage({ steps, currentState, onRetry }: SetupPageProps) {
	const formatError = (err: SetupStep["error"]): string => {
		if (!err) return "Unknown error"
		if (typeof err === "string") return err
		if (typeof err === "object") {
			if ("Error" in (err as any) && typeof (err as any).Error === "string") return (err as any).Error
			if ("Json" in (err as any)) {
				try {
					return JSON.stringify((err as any).Json)
				} catch {
					return "Unknown error"
				}
			}
			try {
				return JSON.stringify(err)
			} catch {
				return "Unknown error"
			}
		}
		return String(err)
	}

	let effectiveSteps = PreDefinedSteps.map((predefinedStep) => {
		const stepUpdate = steps.find((s) => s.step === predefinedStep.step)
		if (stepUpdate) {
			return { ...predefinedStep, ...stepUpdate }
		}
		return predefinedStep
	})
	const hasFailure = effectiveSteps.some((s) => s.is_failed)
	effectiveSteps = effectiveSteps.map((s) => ({ ...s, is_running: false }))
	if (!hasFailure) {
		const nextIdx = effectiveSteps.findIndex((s) => !s.is_completed && !s.is_failed)
		if (nextIdx !== -1) {
			effectiveSteps[nextIdx].is_running = true
		}
	}

	return (
		<div className="h-full w-full flex justify-center p-4 sm:p-6 md:p-8 bg-background">
			<motion.div
				className="w-full max-w-md md:max-w-lg space-y-4"
				initial={{ opacity: 0, y: 20 }}
				animate={{ opacity: 1, y: 0 }}
				transition={{ duration: 0.5 }}
			>
				<Card className="border-border/50">
					<CardHeader className="pb-3">
						<CardTitle className="text-base">Setup Process</CardTitle>
						<CardDescription className="text-xs">Automatic configuration in progress</CardDescription>
					</CardHeader>
					<CardContent className="space-y-2">
						{effectiveSteps.map((step, index) => (
							<motion.div
								key={step.step}
								className="flex items-center space-x-3 p-2 rounded-md border border-border/30"
								initial={{ opacity: 0, x: -20 }}
								animate={{ opacity: 1, x: 0 }}
								transition={{ delay: index * 0.1 }}
							>
								<AnimatePresence mode="wait">
									{step.is_failed ? (
										<motion.div key="failed" initial={{ scale: 0 }} animate={{ scale: 1 }} exit={{ scale: 0 }}>
											<AlertTriangle className="h-4 w-4 text-destructive" />
										</motion.div>
									) : step.step === currentState.step && currentState.is_running ? (
										<motion.div key="loading" initial={{ scale: 0 }} animate={{ scale: 1 }} exit={{ scale: 0 }}>
											<Loader2 className="h-4 w-4 text-primary animate-spin" />
										</motion.div>
									) : step.is_completed ? (
										<motion.div key="complete" initial={{ scale: 0 }} animate={{ scale: 1 }} exit={{ scale: 0 }}>
											<CheckCircle className="h-4 w-4 text-green-500" />
										</motion.div>
									) : (
										<motion.div key="pending" initial={{ scale: 0 }} animate={{ scale: 1 }} exit={{ scale: 0 }}>
											<Circle className="h-4 w-4 text-muted-foreground" />
										</motion.div>
									)}
								</AnimatePresence>
								<div className="flex-1 min-w-0">
									<h3 className="text-sm font-medium text-foreground truncate">{step.title}</h3>
									<p className="text-xs text-muted-foreground">{step.description}</p>
								</div>
							</motion.div>
						))}
					</CardContent>
				</Card>

				<AnimatePresence>
					{currentState.is_failed && (
						<motion.div
							initial={{ opacity: 0, height: 0 }}
							animate={{ opacity: 1, height: "auto" }}
							exit={{ opacity: 0, height: 0 }}
						>
							<Card className="border-destructive/50 bg-destructive/5">
								<CardContent className="pt-4">
									<div className="flex items-start space-x-3">
										<AlertTriangle className="h-4 w-4 text-destructive mt-0.5 flex-shrink-0" />
										<div className="flex-1 min-w-0">
											<h3 className="text-sm font-medium text-destructive">Setup Failed</h3>
											<div className="mt-2 p-2 bg-muted rounded-md font-mono text-xs">
												<div className="text-destructive whitespace-pre-wrap break-words">
													Error: {formatError(currentState.error)}
												</div>
												<div className="text-muted-foreground">at setupProcess (setup.js:42:15)</div>
											</div>
											<div className="mt-4 flex gap-2">
												<Button variant="outline" size="sm" onClick={onRetry}>
													Retry Setup
												</Button>
											</div>
										</div>
									</div>
								</CardContent>
							</Card>
						</motion.div>
					)}
				</AnimatePresence>

				{currentState.is_failed && (
					<motion.div className="flex justify-center" initial={{ opacity: 0 }} animate={{ opacity: 1 }}>
						<Button variant="outline" size="sm" onClick={onRetry}>
							Retry Setup
						</Button>
					</motion.div>
				)}
			</motion.div>
		</div>
	)
}
