package app

// RegisterUpgradeHandlers registers the handlers of on-chain upgrades. There
// are none yet: the chain has not launched. Each future upgrade adds its
// handler and its store changes here, and a record in docs/decision-log.md.
func (app *App) RegisterUpgradeHandlers() {}
