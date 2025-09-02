"use client"

import { Component, type ReactNode } from "react"
import { ErrorModal } from "./error-modal"

interface ErrorBoundaryState {
  hasError: boolean
  error?: Error
  errorInfo?: any
}

interface ErrorBoundaryProps {
  children: ReactNode
  fallback?: ReactNode
  onError?: (error: Error, errorInfo: any) => void
}

export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  constructor(props: ErrorBoundaryProps) {
    super(props)
    this.state = { hasError: false }
  }

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return {
      hasError: true,
      error,
    }
  }

  componentDidCatch(error: Error, errorInfo: any) {
    this.setState({
      error,
      errorInfo,
    })

    if (this.props.onError) {
      this.props.onError(error, errorInfo)
    }

    // Log to console for development
    console.error("Error caught by boundary:", error, errorInfo)
  }

  handleRetry = () => {
    this.setState({ hasError: false, error: undefined, errorInfo: undefined })
  }

  handleClose = () => {
    this.setState({ hasError: false })
  }

  render() {
    if (this.state.hasError) {
      if (this.props.fallback) {
        return this.props.fallback
      }

      return (
        <ErrorModal
          isOpen={true}
          onClose={this.handleClose}
          title="Application Error"
          description="The application encountered an unexpected error. You can try refreshing the page or contact support if the problem continues."
          error={{
            message: this.state.error?.message || "Unknown error occurred",
            stack: this.state.error?.stack,
            timestamp: new Date().toISOString(),
            context: this.state.errorInfo,
          }}
          onRetry={this.handleRetry}
          severity="error"
        />
      )
    }

    return this.props.children
  }
}
