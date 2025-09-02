"use client"

import { useState } from "react"
import { motion } from "framer-motion"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Label } from "@/components/ui/label"
import { AlertTriangle, Key, Eye, EyeOff } from "lucide-react"

interface AuthPageProps {
  onComplete: () => void
  onError: (error: string) => void
}

export function AuthPage({ onComplete, onError }: AuthPageProps) {
  const [apiKey, setApiKey] = useState("sk-1234567890abcdef1234567890abcdef")
  const [showApiKey, setShowApiKey] = useState(true)
  const [isValidating, setIsValidating] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const validateApiKey = async () => {
    if (!apiKey.trim()) {
      setError("API key is required")
      return
    }

    setIsValidating(true)
    setError(null)

    try {
      // Simulate API validation
      await new Promise((resolve) => setTimeout(resolve, 1200))

      // Simulate validation failure (20% chance)
      if (Math.random() < 0.2) {
        throw new Error("Invalid API key format or expired token")
      }

      onComplete()
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : "Authentication failed"
      setError(errorMessage)
      onError(errorMessage)
    } finally {
      setIsValidating(false)
    }
  }

  return (
    <div className="h-full w-full flex items-center justify-center p-4 bg-background">
      <motion.div
        className="w-full max-w-sm space-y-4"
        initial={{ opacity: 0, scale: 0.95 }}
        animate={{ opacity: 1, scale: 1 }}
        transition={{ duration: 0.4 }}
      >
        <motion.div
          className="text-center space-y-2"
          initial={{ opacity: 0, y: -10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.2 }}
        >
          <div className="mx-auto w-10 h-10 bg-primary/10 rounded-full flex items-center justify-center">
            <Key className="h-5 w-5 text-primary" />
          </div>
          <h1 className="text-xl font-bold text-foreground">Authentication</h1>
          <p className="text-sm text-muted-foreground">Enter your API key to continue</p>
        </motion.div>

        <motion.div initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: 0.3 }}>
          <Card>
            <CardHeader className="pb-3">
              <CardTitle className="text-base">API Key Required</CardTitle>
              <CardDescription className="text-xs">Provide your valid API key</CardDescription>
            </CardHeader>
            <CardContent className="space-y-3">
              <div className="space-y-2">
                <Label htmlFor="apikey" className="text-sm">
                  API Key
                </Label>
                <div className="relative">
                  <Input
                    id="apikey"
                    type={showApiKey ? "text" : "password"}
                    placeholder="sk-..."
                    value={apiKey}
                    onChange={(e) => setApiKey(e.target.value)}
                    disabled={isValidating}
                    className="pr-10 text-sm"
                  />
                  <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    className="absolute right-0 top-0 h-full px-3 py-2 hover:bg-transparent"
                    onClick={() => setShowApiKey(!showApiKey)}
                  >
                    {showApiKey ? (
                      <EyeOff className="h-4 w-4 text-muted-foreground" />
                    ) : (
                      <Eye className="h-4 w-4 text-muted-foreground" />
                    )}
                  </Button>
                </div>
              </div>

              {error && (
                <motion.div
                  initial={{ opacity: 0, height: 0 }}
                  animate={{ opacity: 1, height: "auto" }}
                  exit={{ opacity: 0, height: 0 }}
                >
                  <Card className="border-destructive/50 bg-destructive/5">
                    <CardContent className="pt-3">
                      <div className="flex items-start space-x-2">
                        <AlertTriangle className="h-4 w-4 text-destructive mt-0.5 flex-shrink-0" />
                        <div className="flex-1 min-w-0">
                          <h3 className="text-sm font-medium text-destructive">Auth Failed</h3>
                          <div className="mt-1 p-2 bg-muted rounded-md font-mono text-xs">
                            <div className="text-destructive truncate">Error: {error}</div>
                            <div className="text-muted-foreground">at validateCredentials (auth.js:28:12)</div>
                          </div>
                        </div>
                      </div>
                    </CardContent>
                  </Card>
                </motion.div>
              )}

              <Button onClick={validateApiKey} disabled={isValidating || !apiKey.trim()} className="w-full" size="sm">
                {isValidating ? "Validating..." : "Authenticate"}
              </Button>
            </CardContent>
          </Card>
        </motion.div>
      </motion.div>
    </div>
  )
}
