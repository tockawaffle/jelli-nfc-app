"use client"

import { motion } from "framer-motion"
import { Loader2 } from "lucide-react"

export function LoadingScreen() {
	return (
		<div className="h-full w-full flex items-center justify-center bg-background">
			<motion.div
				className="text-center space-y-3"
				initial={{ opacity: 0, scale: 0.8 }}
				animate={{ opacity: 1, scale: 1 }}
				transition={{ duration: 0.6, ease: "easeOut" }}
			>
				<motion.div
					animate={{ rotate: 360 }}
					transition={{ duration: 2, repeat: Number.POSITIVE_INFINITY, ease: "linear" }}
				>
					<Loader2 className="h-8 w-8 text-primary mx-auto" />
				</motion.div>
				<motion.div
					className="space-y-1"
					initial={{ opacity: 0, y: 10 }}
					animate={{ opacity: 1, y: 0 }}
					transition={{ delay: 0.3, duration: 0.5 }}
				>
					<h1 className="text-lg font-semibold text-foreground">Loading Application</h1>
					<p className="text-sm text-muted-foreground">Initializing system...</p>
				</motion.div>
			</motion.div>
		</div>
	)
}
