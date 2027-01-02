# Community reporting coverage

[Qualification and verification](PROD-RECOVERY-05R.md) | 21 December 2026 | Source 5286510

The following is an outbound routing inventory. A mapping may require state or companion data and may emit zero or several messages. A listed mapping does not certify live acceptance.

## EDDN

[Published schemas](https://eddn.edcd.io/schemas/) and [developer rules](https://github.com/EDCD/EDDN/blob/master/docs/Developers.md). Compared all 18 bundled schema documents as JSON. Only the ScanOrganic schema ID differed by a trailing hash. Runtime uses preflight and field filtering. Full schema validation runs in tests.

Input | Schema | Condition
---|---|---
Docked, FSDJump, Scan, Location, SAASignalsFound, CarrierJump | journal/1 | Match session and system context. Enrich coordinates where available. Exclude private fields.
FSSDiscoveryScan, FSSAllBodiesFound, FSSBodySignals | fssdiscoveryscan/1, fssallbodiesfound/1, fssbodysignals/1 | Corresponding system or body
FSSSignalDiscovered | fsssignaldiscovered/1 | Buffered signals grouped by system
NavBeaconScan, CodexEntry, ScanBaryCentre | navbeaconscan/1, codexentry/1, scanbarycentre/1 | Event-specific validation
ApproachSettlement, DockingGranted, DockingDenied | approachsettlement/1, dockinggranted/1, dockingdenied/1 | Corresponding station event
ScanOrganic | scanorganic/1 | Log or Sample only. Body becomes BodyID.
Market, Outfitting, Shipyard | commodity/3, outfitting/2, shipyard/2 | Match companion data and apply station delay. Outfitting/3 builder exists but is outside the normal route.
NavRoute, FCMaterials | navroute/1, fcmaterials_journal/1 | Require matched companion

No standalone SAAScanComplete, black market or carrier materials cAPI feed. Unmapped events can update state but have no independent EDDN send. See [builder](../crates/nexus-uplink/src/eddn.rs).

## EDSM

[Journal API](https://www.edsm.net/en/api-journal-v1) and [dynamic discard list](https://www.edsm.net/api-journal-v1/discard). Eligible live journal events pass through except discarded names. Docked stays enabled. Ship Cargo, ShipLocker, Backpack and FCMaterials stubs can use companion contents. Include transient game, system and ship context as available. Unlike a public schema extract, journal sync may contain personal gameplay data, including future event types. Require explicit account consent. The 141-name [fallback](../crates/nexus-uplink/src/edsm.rs) matched the fetched set at review.

- AfmuRepairs, AppliedToSquadron, ApproachBody, AsteroidCracked, BookDropship, Bounty
- CancelDropship, CapShipBond, CargoTransfer, CarrierBankTransfer, CarrierBuy, CarrierCrewServices
- CarrierDecommission, CarrierDepositFuel, CarrierDockingPermission, CarrierFinance, CarrierJumpCancelled, CarrierJumpRequest
- CarrierModulePack, CarrierNameChange, CarrierStats, CarrierTradeOrder, ChangeCrewRole, ClearSavedGame
- CockpitBreached, CollectItems, ColonisationConstructionDepot, ColonisationContribution, Commander, Continued
- Coriolis, CreateSuitLoadout, CrewAssign, CrewFire, CrewLaunchFighter, CrewMemberJoins
- CrewMemberQuits, CrewMemberRoleChange, CrimeVictim, DataScanned, DatalinkScan, DatalinkVoucher
- DisbandedSquadron, DiscoveryScan, Disembark, DockFighter, DockSRV, DockingCancelled
- DockingDenied, DockingGranted, DockingRequested, DockingTimeout, DropItems, DropshipDeploy
- EDDCommodityPrices, EDDItemSet, EDShipyard, Embark, EndCrewSession, EngineerApply
- EngineerLegacyConvert, EscapeInterdiction, FSSBodySignals, FSSSignalDiscovered, FactionKillBond, FighterDestroyed
- FighterRebuilt, Fileheader, FuelScoop, HeatDamage, HeatWarning, HullDamage
- InvitedToSquadron, JetConeBoost, JetConeDamage, JoinedSquadron, KickCrewMember, LaunchDrone
- LaunchFighter, LaunchSRV, LeaveBody, LeftSquadron, Liftoff, LoadoutEquipModule
- Market, MassModuleStore, MaterialDiscovered, ModuleArrived, ModuleInfo, ModuleStore
- ModuleSwap, Music, NavBeaconScan, NavRoute, NavRouteClear, NewCommander
- NpcCrewRank, Outfitting, PVPKill, Passengers, PowerplayMerits, PowerplayVote
- PowerplayVoucher, ProspectedAsteroid, RebootRepair, ReceiveText, RepairDrone, ReservoirReplenished
- SAASignalsFound, SRVDestroyed, ScanBaryCentre, ScanOrganic, Scanned, Screenshot
- SendText, SharedBookmarkToSquadron, ShieldState, ShipArrived, ShipTargeted, Shipyard
- ShipyardNew, ShutDown, Shutdown, SquadronCreated, SquadronStartup, StartJump
- Status, StoredModules, SuitLoadout, SupercruiseDestinationDrop, SupercruiseEntry, SupercruiseExit
- SwitchSuitLoadout, SystemsShutdown, Touchdown, UnderAttack, VehicleSwitch, WingAdd
- WingInvite, WingJoin, WingLeave

## EDAstro

[API](https://edastro.com/api-info.html) and [current accepting list](https://edastro.com/api/accepting). The returned set exactly matched the four [local field lists](../crates/nexus-uplink/src/edastro.rs). CarrierJumpRequest carries destination and departure, CarrierStats includes carrier identity and operations, Docked sends station facts, ScanOrganic carries biology and body context. Remove other fields. Require a current accepting list. Never forward a generic Scan here.

## Inara

[API reference](https://inara.cz/elite/inara-api-docs/) and [registration guide](https://inara.cz/elite/inara-api-devguide/). Provider hold. The [mapper](../crates/nexus-uplink/src/inara.rs) tracks these journal inputs, including state-only transitions.

- ApproachSettlement, BookDropship, BookTaxi, CancelDropship, CancelTaxi, Cargo
- CarrierJump, CommunityGoal, CreateSuitLoadout, DeleteSuitLoadout, Died, Docked
- DropshipDeploy, EngineerContribution, EngineerCraft, EngineerProgress, EscapeInterdiction, FSDJump
- Friends, Interdicted, Interdiction, LoadGame, Loadout, LoadoutEquipModule
- Location, MaterialCollected, MaterialDiscarded, MaterialTrade, Materials, MissionAbandoned
- MissionAccepted, MissionCompleted, MissionFailed, PVPKill, Powerplay, PowerplayDefect
- PowerplayJoin, PowerplayLeave, PowerplayMerits, PowerplayRank, Progress, Promotion
- Rank, RenameSuitLoadout, Reputation, ScientificResearch, SellShipOnRebuy, SetUserShipName
- ShipLocker, ShipyardBuy, ShipyardNew, ShipyardSell, ShipyardSwap, ShipyardTransfer
- Statistics, StoredModules, StoredShips, SuitLoadout, SupercruiseEntry, SupercruiseExit
- Synthesis, TechnologyBroker, Touchdown, Undocked

Mapped API operations including the transport profile check

- addCommanderCombatDeath, addCommanderCombatInterdicted, addCommanderCombatInterdiction, addCommanderCombatInterdictionEscape, addCommanderCombatKill, addCommanderFriend
- addCommanderMission, addCommanderPermit, addCommanderShip, addCommanderTravelCarrierJump, addCommanderTravelDock, addCommanderTravelFSDJump
- addCommanderTravelLand, delCommanderFriend, delCommanderShip, delCommanderSuitLoadout, getCommanderProfile, resetCommanderInventory
- setCommanderCommunityGoalProgress, setCommanderCredits, setCommanderGameStatistics, setCommanderInventory, setCommanderInventoryCargo, setCommanderInventoryMaterials
- setCommanderMissionAbandoned, setCommanderMissionCompleted, setCommanderMissionFailed, setCommanderRankEngineer, setCommanderRankPilot, setCommanderRankPower
- setCommanderReputationMajorFaction, setCommanderReputationMinorFaction, setCommanderShip, setCommanderShipLoadout, setCommanderShipTransfer, setCommanderStorageModules
- setCommanderSuitLoadout, setCommanderTravelLocation, setCommunityGoal, updateCommanderSuitLoadout

Published operations outside the adapter

- addCommanderInventoryCargoItem, addCommanderInventoryItem, addCommanderInventoryMaterialsItem, delCommanderInventoryCargoItem, delCommanderInventoryItem, delCommanderInventoryMaterialsItem
- getCommunityGoalsRecent, setCommanderInventoryCargoItem, setCommanderInventoryItem, setCommanderInventoryMaterialsItem

Inventory uses state snapshots instead of item deltas. Recent goal queries are reads. Match the journal identity to the personal key, keep development marking and check individual event results. This inventory checks operation coverage. Field-level provider acceptance remains open.
