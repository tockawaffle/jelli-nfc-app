export enum SetupSteps {
	SetupStarted = "SetupStarted",
	CheckIfReaderIsConnectedAndSupported = "CheckIfReaderIsConnectedAndSupported",
	CheckUserIsAuthenticated = "CheckUserIsAuthenticated",
	CheckIfUserHasAccessToTheApp = "CheckIfUserHasAccessToTheApp",
	ConnectToWebApp = "ConnectToWebApp",
	Complete = "Complete",
}
