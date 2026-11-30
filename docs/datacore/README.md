---
title: "The data file: DataCore record map"
tags: [docs, datacore]
updated: 2026-11-30
---

# The data file: DataCore record map

Everything this repo publishes is read out of one file per channel, `Data.p4k`. Inside it, `Data/Game2.dcb` is the DataCore: every gameplay record the client ships, as typed structs. This note maps the whole DataCore for both installed channels, says which folders [the datasets](../datasets/README.md) read, and points at the per-system notes that document the records field by field. The notes exist so that a dataset or a simulation can be built from what the records hold, with nothing guessed.

| | LIVE | PTU |
|---|---|---|
| Build | 4.10.201.48085 (`sc-alpha-4.10.0`) | 5.0.202.46035 (`sc-alpha-5.0.0`) |
| `Data.p4k` | 162.4 GB | 169.2 GB |
| DataCore records | 63,440 | 66,346 |
| Record folders | 249 | 254 |
| Struct types | 5,026 | 5,117 |

The published PTU datasets (`data-ptu/`) are built from the same 5.0.202.46035 (PTU r4).

## System notes

| Note | Covers |
|---|---|
| [fire](fire.md) | Fire rules, what can ignite, burn and be put out, and every fire field the records carry |
| [item-resource-network](item-resource-network.md) | Power, coolant and heat, fuel, life support, component misfires and wear |
| [damage-health](damage-health.md) | Damage types, health and resistances, armour, penetration, shields, explosions |
| [ordnance-sensors](ordnance-sensors.md) | Missiles, bombs, mines, racks, countermeasures, radar, signatures, lock |
| [quantum-flight](quantum-flight.md) | Quantum drives, interdiction, jump points, thrusters, IFCS, fuel |
| [rooms-atmosphere](rooms-atmosphere.md) | Rooms, connectors, gases, life support, and what the air does to an actor |
| [live-vs-ptu](live-vs-ptu.md) | Every folder, struct and field that differs between the two builds |

## How these notes are made

`scripts/dcb_census.py` walks a full StarBreaker dump of the DataCore (one JSON file per record) and counts every struct type and field: presence, value kinds, numeric range, the distinct values when there are few, child struct types and reference targets. The notes are written from that census and from the records themselves.

```sh
SB=~/git/StarBreaker/target/release/starbreaker
$SB dcb extract --p4k "$SC_ROOT/LIVE/Data.p4k" -o .tmp/dcb-live --format json   # 3.2 GB, a few seconds
$SB dcb extract --p4k "$SC_ROOT/PTU/Data.p4k"  -o .tmp/dcb-ptu  --format json
uv run python scripts/dcb_census.py build .tmp/dcb-live .tmp/dcb-profile/live.json
uv run python scripts/dcb_census.py build .tmp/dcb-ptu  .tmp/dcb-profile/ptu.json
uv run python scripts/dcb_census.py show  .tmp/dcb-profile/live.json .tmp/dcb-profile/ptu.json EntityFireHazard
uv run python scripts/dcb_census.py find  .tmp/dcb-profile/live.json Misfire
uv run python scripts/dcb_census.py diff  .tmp/dcb-profile/live.json .tmp/dcb-profile/ptu.json
```

Two more commands read the dump itself: `where <dump-dir> <StructType>` lists which records hold a struct, by folder and item type, and `record <file> [chars]` prints one record compactly.

After changing a domain, `scripts/dataset_diff.py <data-before> <data-after>` proves the change only added: it fails when an existing key, value, row or row order differs, and lists any new JSON nulls. Copy `data/` aside before the reparse to have the "before".

`.tmp/` is ignored by git. The dump is for reading and documenting; the datasets are still built by the Rust binary straight from `Data.p4k`.

Reading a record: `_RecordName_` is `<RootType>.<name>`, `_RecordId_` the GUID, `_RecordValue_` the struct. A string starting `file://` references another record. `_Pointer_: "ptr:N"` names a struct inside the record and `"_PointsTo_:ptr:N"` refers to it (state machines use this for their states). A field holding one value across every record is usually a default nobody has tuned; the notes say so with the count.

## What the DataCore does not hold

- Vehicle definitions (parts tree, hull health per part, mass): CryXML under `Data/Scripts/Entities/Vehicles/Implementations/Xml/`, read by [game-ships](../datasets/game-ships.md).
- Ship and station interiors (which rooms exist, their volumes, which door joins which): object containers, `Data/ObjectContainers/**/*.socpak`. [Room and door classes](rooms-atmosphere.md#rooms) are DataCore records; their placement is not.
- Default keybinds and options: `Data/Libs/Config/defaultProfile.xml` and `attributes.xml`, read by [game-keybinds](../datasets/game-keybinds.md) and [game-attributes](../datasets/game-attributes.md).
- Text: `Data/Localization/<language>/global.ini`.
- Shop stock and prices, contract pay scaling, most loot odds at run time: server side. The client holds rules and tables, not the live economy.

## Folders a dataset reads

38 of 254 folders, holding 45,640 of the 63,440 LIVE records. A dataset reading a folder does not mean it reads every field: `entities` alone has 24 root struct types and the [system notes](#system-notes) list what is skipped.

| Folder | LIVE | PTU | Root struct types | Read by |
|---|---|---|---|---|
| `entities` | 27,679 | 28,547 | `EntityClassDefinition` 27394, `VehicleLandingGearSystem` 137, `OperatorModeAvailabilityParams` 36, +21 more | [game-armor](../datasets/game-armor.md), [game-atmosphere](../datasets/game-atmosphere.md), [game-blueprints](../datasets/game-blueprints.md), [game-bodies](../datasets/game-bodies.md), [game-commodities](../datasets/game-commodities.md), [game-ship-components](../datasets/game-ship-components.md), [game-consumables](../datasets/game-consumables.md), [game-fire](../datasets/game-fire.md), [game-fps-weapons](../datasets/game-fps-weapons.md), [game-item-sources](../datasets/game-item-sources.md), [game-item-tags](../datasets/game-item-tags.md), [game-mining-spawns](../datasets/game-mining-spawns.md), [game-npc-loadouts](../datasets/game-npc-loadouts.md), [game-ordnance](../datasets/game-ordnance.md), [game-paints](../datasets/game-paints.md), [game-salvage](../datasets/game-salvage.md), [game-ships](../datasets/game-ships.md), [game-starmap](../datasets/game-starmap.md), [game-weapons](../datasets/game-weapons.md) |
| `missionbroker` | 2,584 | 2,584 | `MissionBrokerEntry` | [game-missions](../datasets/game-missions.md) |
| `actor` | 2,511 | 2,905 | `EntityClassDefinition` 2313, `ActorStanceSpeedsInfo` 53, `ActorStanceDimensionsInfo` 35, +36 more | game-npc-loadouts |
| `missiondata` | 2,476 | 2,718 | `MissionLocationTemplate` 2105, `MissionItem` 228, `MissionOrganization` 69, +7 more | game-missions |
| `starmap` | 2,137 | 2,137 | `StarMapObject` 2132, `EntityClassDefinition` 2, `StarMapMissionObject` 1, +2 more | game-bodies, game-commodities, game-mining-spawns, game-missions, game-starmap |
| `crafting` | 1,966 | 2,068 | `CraftingBlueprintRecord` 1635, `BlueprintPoolRecord` 176, `CraftingQualityQuantizationRecord` 63, +7 more | game-blueprints, game-commodities, [game-refining](../datasets/game-refining.md), [game-wikelo-trades](../datasets/game-wikelo-trades.md) |
| `scitemmanufacturer` | 1,240 | 1,243 | `SCItemManufacturer` 1239, `ShopFranchise` 1 | [game-manufacturers](../datasets/game-manufacturers.md) |
| `harvestable` | 901 | 908 | `HarvestablePreset` 572, `SubHarvestableConfigRecord` 118, `SubHarvestableMultiConfigRecord` 104, +3 more | game-item-sources, game-mining-spawns |
| `contracts` | 661 | 794 | `ContractTemplate` 490, `ContractGenerator` 112, `MissionModuleHierarchy` 43, +5 more | game-blueprints, game-item-sources, game-wikelo-trades |
| `inventorycontainers` | 600 | 598 | `InventoryContainer` 596, `LandingZoneInventory` 3, `InventoryContainerManager` 1 | game-armor, game-ship-components, [game-containers](../datasets/game-containers.md), game-ships |
| `reputation` | 530 | 543 | `SReputationStandingParams` 380, `SReputationRewardAmount` 58, `SReputationScopeParams` 46, +6 more | game-missions, [game-reputation](../datasets/game-reputation.md), game-wikelo-trades |
| `lootgeneration` | 528 | 572 | `LootArchetype` 233, `LootTable` 161, `LootTableV3Record` 59, +5 more | [game-loot](../datasets/game-loot.md) |
| `loadoutkits` | 426 | 705 | `SLoadoutAssortment` 320, `LoadoutKit` 106 | game-npc-loadouts |
| `mining` | 307 | 309 | `MineableComposition` 249, `MineableElement` 46, `MiningGlobalParams` 7, +2 more | game-commodities, [game-mining](../datasets/game-mining.md), game-mining-spawns |
| `ammoparams` | 249 | 256 | `AmmoParams` | [game-ammo](../datasets/game-ammo.md), game-fire, game-ordnance, game-ships, game-weapons |
| `lawsystem` | 249 | 264 | `SecurityNetworkManifest` 82, `SecurityNetworkRoomSettings` 70, `InfractionDefinition` 43, +2 more | [game-law](../datasets/game-law.md), game-missions, game-starmap |
| `roomsystem` | 220 | 230 | `AtmosphereStateTemplate` 67, `RadiationStateTemplate` 60, `AtmosphericCompositionTemplate` 30, +13 more | game-atmosphere, game-bodies, game-fire |
| `factions` | 137 | 179 | `Faction` 60, `FactionReputation` 39, `EntityClassDefinition` 38 | game-missions, game-wikelo-trades |
| `cargomanifest` | 82 | 82 | `CargoManifest` | [game-cargo](../datasets/game-cargo.md) |
| `gamemode` | 54 | 51 | `GameMode` 24, `SEAGlobalSpecialLoadout` 12, `EntityDefaultLoadoutParams` 9, +5 more | game-ships (top-level records only) |
| `actorstatuscomponent` | 27 | 36 | `ActorStatusComponent` 25, `ActorStatusGlobalParams` 1, `MedicalItemTierConfig` 1 | game-atmosphere |
| `missiongiver` | 23 | 23 | `MissionGiver` | game-missions |
| `damage` | 19 | 19 | `DamageResistanceMacro` 12, `DamageMacro` 7 | game-armor |
| `refiningprocess` | 9 | 9 | `RefiningProcess` | game-refining |
| `globalshopparams` | 4 | 4 | `GlobalShopTerminalParams` 1, `GlobalShopCommodityParams` 1, `GlobalShopSellingParams` 1, +1 more | [game-shops](../datasets/game-shops.md) |
| `jumppoints` | 4 | 4 | `GlobalJumpPointParams` 1, `JumpTravelCameraParams` 1, `GlobalJumpTunnelHostParams` 1, +1 more | [game-quantum](../datasets/game-quantum.md) |
| `commodityconfiguration` | 3 | 3 | `CommodityDamageConfiguration` | game-commodities |
| `ssolarsystem` | 3 | 3 | `SSolarSystem` | game-starmap |
| `actorstaminacomponent` | 2 | 2 | `EntityClassDefinition` 1, `ActorStaminaComponent` 1 | game-atmosphere |
| `consumabletypesdatabase` | 1 | 1 | `ConsumableTypeDatabase` | game-consumables |
| `globalcargoloadingparams` | 1 | 1 | `GlobalCargoLoadingParams` | game-cargo |
| `globalquantumdriveparams` | 1 | 1 | `QuantumDriveGlobalParams` | game-bodies, game-quantum, game-starmap |
| `itemresourcenetwork` | 1 | 1 | `ItemResourceNetworkGlobal` | game-fire |
| `resourcetypedatabase` | 1 | 1 | `ResourceTypeDatabase` | game-commodities, game-refining |
| `sglobalsalvagerepairbeamparams` | 1 | 1 | `SGlobalSalvageRepairBeamParams` | game-salvage |
| `starmapamenitytypes` | 1 | 1 | `StarMapAmenityTypes` | game-starmap |
| `tagdatabase` | 1 | 1 | `TagDatabase` | game-item-sources, game-item-tags, game-loot, game-npc-loadouts |
| `vehiclesalvageglobalparams` | 1 | 1 | `VehicleSalvageGlobalParams` | game-salvage |

`entities` by subfolder (LIVE records): `scitem/ships` 8,712, `scitem/characters` 5,044, `scitem/carryables` 2,578, `scitem/usables` 1,851, `scitem/doors` 1,503, `spaceships` 1,064, `scitem/human` 896, `scitem/weapons` 793, `scitem/shopdisplays` 682, `scitem/mission_entities` 499, `mineable` 269, `.` 229, `scitem/flair` 209, `scitem/prop` 163, `scitem/decals` 151, `scitem/storage` 148, `scitem/atc` 139, `scitem/gameplayinteractables` 123, `scitem/vehicles` 121, `scitem/lootables` 102, `scitem/environments` 102, `scitem` 95, `physicalizedjobboard` 93, `scitem/access` 90.

## Folders no dataset reads

216 folders, 17,800 LIVE records. Most are presentation (UI canvases, audio, cameras, animation, dialogue). The ones with gameplay numbers are marked with the note that covers them.

| Folder | LIVE | PTU | Root struct types | Note |
|---|---|---|---|---|
| `ui` | 5,941 | 6,011 | `BuildingBlocks_Canvas` 3874, `BuildingBlocks_Style` 696, `InteriorMapSectionDefinition` 226, +73 more |  |
| `tintpalettes` | 2,490 | 2,562 | `TintPaletteTree` |  |
| `communicationname` | 1,773 | 1,777 | `CommunicationName` 1772, `CommunicationChannelName` 1 |  |
| `commsnotifications` | 874 | 874 | `CommsNotification` |  |
| `audio` | 672 | 687 | `GPUParticleAudio` 205, `UIAudioDefinition` 130, `ProceduralPlanetAudioTagAndEventsDef` 67, +37 more |  |
| `hints` | 669 | 669 | `HintTriggerData` 348, `HintUIData` 321 |  |
| `character` | 511 | 513 | `Character` 504, `EntityClassDefinition` 6, `DefaultPlayerLoadoutEntitlementRecord` 1 |  |
| `cameras` | 433 | 433 | `Camera` 428, `CinematicCameraControllerSetup` 1, `SuggestedFOVSetup` 1, +3 more |  |
| `dialoguecontextbank` | 366 | 366 | `DialogueContextBank` |  |
| `npcpool` | 0 | 340 | `NPCClassPool` 313, `NPCArchetype` 27 |  |
| `weaponproceduralclip` | 287 | 287 | `WeaponProceduralClip` |  |
| `tacticalquery` | 273 | 275 | `TacticalQuery` 206, `TQSOptionContentRecord` 67 |  |
| `journalentry` | 201 | 201 | `JournalEntry` 200, `SReputationJournalEntryHandlerParams` 1 |  |
| `autospawn` | 0 | 188 | `EncounterIndex` 105, `AutoSpawn` 44, `AutoSpawns` 37, +2 more |  |
| `aiwavecollection` | 184 | 184 | `AIWaveCollection` |  |
| `aiprofile` | 176 | 176 | `SkillDefinitions` 69, `AIVisualFieldParams` 29, `AIVisualFieldProfile` 15, +11 more |  |
| `dialoguecontext` | 173 | 173 | `DialogueContext` |  |
| `megamap` | 162 | 162 | `MegaMap` |  |
| `communicationconfig` | 154 | 154 | `CommunicationConfig` |  |
| `foley` | 149 | 149 | `FoleyDefinition` 78, `FoleyBone` 37, `FoleyFootstepDefinition` 29, +1 more |  |
| `voicesingle` | 143 | 143 | `VoiceSingle` |  |
| `transitsystem` | 128 | 128 | `EntityClassDefinition` |  |
| `interactionconditions` | 102 | 103 | `InteractionConditionPreset` 101, `ShopInteractionData` 1 |  |
| `weaponproceduralrecoil` | 96 | 98 | `WeaponProceduralRecoilConfigDef` |  |
| `musiclogic` | 95 | 96 | `MusicLogicSwitchValue` 47, `MusicLogicParameter` 31, `MusicLogicEventList` 9, +2 more |  |
| `instancedinterior` | 85 | 85 | `EntityClassDefinition` 84, `InstancedInteriorLocationMap` 1 |  |
| `radarsystem` | 82 | 82 | `ScanDisplayInstanceParams` 40, `ScanDisplayLayoutParams` 16, `ScanCustomDataDef` 15, +7 more | [game-ordnance](../datasets/game-ordnance.md), [game-ship-components](../datasets/game-ship-components.md) (`RadarSystemGlobalParams` only); [ordnance-sensors](ordnance-sensors.md) |
| `vehicle` | 76 | 77 | `VehicleRole` 61, `VehicleCareer` 11, `VehicleCareerList` 1, +3 more | [quantum-flight](quantum-flight.md) |
| `crewmanifest` | 58 | 68 | `CrewManifest` |  |
| `actorproceduralrecoil` | 66 | 66 | `ActorProceduralRecoilModifiers` 33, `ActorProceduralRecoilConfig` 33 |  |
| `transportsystem` | 62 | 65 | `EntityClassDefinition` 47, `BuildingBlocks_Canvas` 9, `TransportCarriageAnnouncements` 4, +2 more |  |
| `voicebundle` | 60 | 60 | `VoiceBundle` |  |
| `weaponproceduralanimation` | 57 | 57 | `WeaponProceduralAnimation` |  |
| `actorhealthcomponent` | 51 | 53 | `HealthTemplate` 18, `BodyHealthConfig` 17, `BodyMapping` 10, +1 more | [rooms-atmosphere](rooms-atmosphere.md) |
| `conversation` | 46 | 46 | `Conversation` 39, `ConversationStickyFilter` 5, `CinematicConversationSettings` 1, +1 more |  |
| `level` | 46 | 46 | `Level` |  |
| `characternamedata` | 43 | 44 | `CharacterRandomNameParams` |  |
| `missiontype` | 42 | 42 | `MissionType` |  |
| `communicationchannelname` | 41 | 41 | `CommunicationChannelName` |  |
| `videocommschannels` | 38 | 38 | `CommsChannelDef` |  |
| `franchises` | 36 | 36 | `ShopFranchise` |  |
| `densityclasses` | 34 | 35 | `SEntityDensityClass` 29, `SEntityDensityClassOverridesRecord` 5 |  |
| `planetdaynighttemperatureparams` | 35 | 35 | `PlanetDayNightTemperatureTemplate` | [rooms-atmosphere](rooms-atmosphere.md) |
| `curves` | 32 | 31 | `SBezierCurveRecord` |  |
| `specialeventdatabase` | 32 | 32 | `SpecialEventManufacturer` 31, `SpecialEventDatabase` 1 |  |
| `factions_legacy` | 27 | 27 | `Faction_LEGACY` |  |
| `environments` | 24 | 24 | `AsteroidFieldComposition` |  |
| `devowners` | 23 | 23 | `DevOwner` |  |
| `rastar` | 22 | 22 | `BuildingBlocks_Canvas` 20, `RaSTaRLibrary` 1, `HologramParams` 1 |  |
| `characterserializationpresets` | 20 | 20 | `CharacterSerializationSettingsPreset` |  |
| `missionscenarios` | 20 | 20 | `MissionScenario` 15, `ScenarioProgress` 5 |  |
| `playeranimatedinteractiontemplates` | 20 | 20 | `PlayerAnimatedInteractionTemplate` |  |
| `creatures` | 19 | 19 | `EntityClassDefinition` |  |
| `dynamiccameraeffects` | 18 | 18 | `DynamicCameraEffects` 16, `DynamicCameraEffectsList` 1, `ConstantDOFGlobalData` 1 |  |
| `entitlementpolicies` | 17 | 17 | `DefaultEntitlementRecord` 11, `WebCustomizationDebug` 1, `CorpseInteractionParams` 1, +4 more |  |
| `capacitorassignment` | 16 | 16 | `CapacitorAssignmentInputOutputDef` |  |
| `proceduralanimations` | 16 | 16 | `ProceduralAnimation` |  |
| `vfx` | 16 | 16 | `ShieldTypeParams` 6, `DematerializeAnimation` 1, `DamageMapGlobalParams` 1, +8 more |  |
| `announcer` | 15 | 15 | `Announcer` |  |
| `dialoguecontentbank` | 15 | 15 | `DialogueContentBank` |  |
| `globalinventoryparams` | 15 | 15 | `InteractionPointTemplate` |  |
| `servicebeacon` | 15 | 15 | `ServiceBeaconParams` 6, `ContractTemplate` 6, `ContractGenerator` 1, +2 more |  |
| `dialoguerealm` | 13 | 13 | `DialogueRealm` |  |
| `factionidentity` | 0 | 13 | `FactionIdentity` |  |
| `playernotificationsystem` | 13 | 13 | `NotificationDef` 12, `PlayerNotificationBannerManagerGlobalParams` 1 |  |
| `traversalcostconfig` | 13 | 13 | `TraversalCostConfig` |  |
| `formation` | 11 | 11 | `Formation` 10, `RadialFormation` 1 |  |
| `hcdgrouppreset` | 0 | 11 | `HierarchicalContextualDataPresetRecord` |  |
| `intoxication` | 11 | 11 | `IntoxicationWheeledModifierParams` 8, `IntoxicationIFCSModifierParams` 2, `IntoxicationTurretModifierParams` 1 |  |
| `scitemcommscomponentsetup` | 11 | 11 | `SCItemCommsComponentSetup` |  |
| `aimotive` | 10 | 10 | `AIMotiveList` |  |
| `moveviewrestrictionpenalties` | 10 | 10 | `ArmorMoveViewRestrictions` 5, `MoveViewRestrictionPenalty` 5 |  |
| `actorabilitycomponent` | 9 | 9 | `PlayerLimitationsProfile` 6, `ActorAbilityComponent` 3 |  |
| `aianimationdata` | 9 | 9 | `AIMeleeCombatConfig` |  |
| `genericmobiterminals` | 9 | 9 | `EntityClassDefinition` |  |
| `conversationbank` | 8 | 8 | `ConversationBank` |  |
| `dynamiclightingrig` | 8 | 8 | `SCDynamicLightingRigGlobalParams` |  |
| `hudparams` | 8 | 8 | `SProjectedHudParams` 4, `SVehicleHudParams` 1, `SAimableGimbalModeLabels` 1, +2 more |  |
| `rendererpresets` | 8 | 8 | `CameraLensParams` |  |
| `commsnotificationstages` | 7 | 7 | `EntityClassDefinition` 4, `CommsNotificationStage` 3 |  |
| `ifcs` | 7 | 7 | `ESPParams` 5, `SIFCSGameModeParams` 1, `SIFCSEsp` 1 | [quantum-flight](quantum-flight.md) |
| `scitemdisplayscreenpreset` | 7 | 7 | `SCItemDisplayScreenPreset` |  |
| `trackview` | 7 | 7 | `CameraTransitionInterpolationCurveRecord` 5, `CinematicFlightPointsRecord` 2 |  |
| `vehiclecombat` | 7 | 7 | `SVehicleAiDamageModifiers` 6, `SAimableGameModeParams` 1 |  |
| `closecombat` | 6 | 6 | `TakeDownConfig` 5, `ActorRestrainConfig` 1 |  |
| `initialdamageoverrides` | 6 | 6 | `InitialDamageOverride` | [damage-health](damage-health.md) |
| `landingpadsize` | 6 | 6 | `LandingPadSize` | [quantum-flight](quantum-flight.md) |
| `playerchoicemenutypes` | 6 | 6 | `PlayerChoiceMenuType` |  |
| `procbreathing` | 6 | 6 | `ProcBreathingSetup` 3, `ProcBreathingCurveDatabase` 3 |  |
| `scarryableikinteractionlist` | 6 | 6 | `SCarryableIKInteractionList` |  |
| `inputpromptconfig` | 5 | 5 | `InputPromptConfig` |  |
| `prop` | 5 | 5 | `EntityClassDefinition` |  |
| `targetselector` | 5 | 5 | `STargetableItemTypesRecord` 2, `STargetingMethodRecord` 2, `STargetSelectorGlobalTargetingParams` 1 | [ordnance-sensors](ordnance-sensors.md) |
| `weaponmisfiredef` | 5 | 5 | `WeaponMisfireDef` | [item-resource-network](item-resource-network.md) |
| `grips` | 4 | 4 | `Grip` |  |
| `journalentrytype` | 4 | 4 | `JournalEntryType` |  |
| `vibrations` | 4 | 4 | `SVibrationDef` 3, `SVibrationVehicleDef` 1 |  |
| `voicechannelsettingsrecord` | 4 | 4 | `VoiceChannelSettingsRecord` |  |
| `actorgforcecomponent` | 3 | 3 | `ActorGForceComponent` |  |
| `ammobox` | 3 | 3 | `EntityClassDefinition` |  |
| `chatchannelfilters` | 3 | 3 | `ChatChannelFilterRecord` |  |
| `gamemodule` | 3 | 3 | `GameModule` |  |
| `miningaudioparams` | 3 | 3 | `MiningAudioParams` |  |
| `motionstatemachine` | 3 | 3 | `MotionGraph` 1, `SCProneMotionGraphDef` 1, `SMannequinActionDefRecord` 1 |  |
| `playerdockcontextcomponent` | 3 | 3 | `GameNotificationDockItemParams` 2, `PlayerDockContextComponentGlobalParams` 1 |  |
| `procedurallayout` | 3 | 3 | `ProceduralLayoutGraph` 2, `FactionPalettes` 1 |  |
| `starmappreset` | 0 | 3 | `StarMapPreset` | [quantum-flight](quantum-flight.md) |
| `transponder` | 3 | 3 | `EntityClassDefinition` | [ordnance-sensors](ordnance-sensors.md) |
| `turret` | 3 | 3 | `STurretHealthModifierDef` 1, `STurretESP` 1, `STurretGlobalParams` 1 |  |
| `aiglobalsettings` | 2 | 2 | `AITargetingFormulaSettings` 1, `AIFireDisciplineSettings` 1 |  |
| `areaservices` | 2 | 2 | `AreaServices` |  |
| `chatcommandfastaccess` | 2 | 2 | `ChatCommandFastAccess` |  |
| `communicationsystem` | 2 | 2 | `CommunicationAutoMannequinTagsConfig` 1, `CommunicationChannelConfig` 1 |  |
| `fovaspectratiorangetables` | 2 | 2 | `ActorFOVViewParams` |  |
| `globalinteractionparams` | 2 | 2 | `SkinInteractableTemplates` 1, `CarryableInteractionsMetadataConfigDef` 1 |  |
| `item` | 2 | 2 | `AnimatedHelmetParams` 1, `Item` 1 |  |
| `leangraph` | 2 | 2 | `LeanGraph` |  |
| `personalinnerthoughtrules` | 2 | 2 | `PersonalInnerThoughtActionRulePreset` |  |
| `proceduralaimrigrecord` | 2 | 2 | `ProceduralAimRigRecord` |  |
| `procedurallandingsetup` | 2 | 2 | `ProceduralLandingSetup` | [quantum-flight](quantum-flight.md) |
| `qteconfigs` | 2 | 2 | `QTERequestConfig` |  |
| `squantumdriveeffecttagstemplate` | 2 | 2 | `SQuantumDriveEffectTemplate` | [quantum-flight](quantum-flight.md) |
| `actorduckingparams` | 1 | 1 | `ActorDuckingParams` |  |
| `actorenvironmentcomponent` | 1 | 1 | `ActorEnvironmentComponent` | [rooms-atmosphere](rooms-atmosphere.md) |
| `actormovementsetsconfig` | 1 | 1 | `ActorMovementSetsConfig` |  |
| `actorviewlimitpresetdatabase` | 1 | 1 | `ActorViewLimitPresetDatabase` |  |
| `ads` | 1 | 1 | `SeatAdsDef` |  |
| `aifiredisciplinesettings` | 1 | 1 | `AIFireDisciplineSettings` |  |
| `aitargetablesettings` | 1 | 1 | `AITargetableSettings` | [ordnance-sensors](ordnance-sensors.md) |
| `analytics` | 1 | 1 | `SAnalyticsEventDatabase` |  |
| `assistshipincombat_mmh.json` | 1 | 1 | `MissionModuleHierarchy` |  |
| `awardservice` | 1 | 1 | `AwardService_Config` |  |
| `chatemoterecord` | 1 | 1 | `ChatEmoteRecord` |  |
| `chatfilteroptions` | 1 | 1 | `ChatFilterOptions` |  |
| `chatmanager` | 1 | 1 | `ChatManagerGlobalParams` |  |
| `communicationatlconfig` | 1 | 1 | `CommunicationATLConfig` |  |
| `communicationvariableconfig` | 1 | 1 | `CommunicationVariableConfig` |  |
| `contextualcommunicationconfig` | 1 | 1 | `ContextualCommunicationConfig` |  |
| `contractawardconfig` | 1 | 1 | `ItemAwardWeightingsRecord` |  |
| `dev` | 1 | 1 | `EntityClassDefinition` |  |
| `elevatorbase_teleportnode.json` | 1 | 1 | `EntityClassDefinition` |  |
| `emotions` | 1 | 1 | `EmotionList` |  |
| `entityaudiocontrollerrtpcsubscriberlistdef` | 1 | 1 | `EntityAudioControllerRtpcSubscriberListDef` |  |
| `evagraph` | 1 | 1 | `EVAGraph` |  |
| `explosiveordnance` | 1 | 1 | `ExplosiveOrdnancePingGlobalParams` | [ordnance-sensors](ordnance-sensors.md) |
| `fidgetconfig` | 1 | 1 | `FidgetConfig` |  |
| `forcefeedback.forcefeedbackeffects.json` | 1 | 1 | `ForceFeedback` |  |
| `fps_headbob-headshake.json` | 1 | 1 | `SHeadOverlayOffset` |  |
| `friendmanager` | 1 | 1 | `FriendManagerGlobalParams` |  |
| `fuelparams` | 1 | 1 | `SCItemSuitFuelParams` | [quantum-flight](quantum-flight.md) |
| `globalarmarkerparams` | 1 | 1 | `ARMarkerGlobalParams` |  |
| `globalcommsnotificationparams` | 1 | 1 | `CommsNotificationsGlobalParams` |  |
| `globalcuttableshapeparams` | 1 | 1 | `SGlobalCuttableShapeParams` |  |
| `globallogoutparams` | 1 | 1 | `SDCLogoutBehaviourDef` |  |
| `globaltutorialparams` | 1 | 1 | `GlobalTutorialParams` |  |
| `gpuparticleaudio` | 1 | 1 | `GPUParticleAudio` |  |
| `handholdgripdatabase` | 1 | 1 | `HandholdGripDatabase` |  |
| `hardwaremouse` | 1 | 1 | `HardwareMouseParams` |  |
| `hazardawarenessparams` | 1 | 1 | `HazardAwarenessParams` | [rooms-atmosphere](rooms-atmosphere.md) |
| `ic_ter_shopping_craftitemcanvas.json` | 1 | 1 | `BuildingBlocks_Canvas` |  |
| `instancebroker.json` | 1 | 1 | `EntityClassDefinition` |  |
| `instancestreaminghelper.json` | 1 | 1 | `EntityClassDefinition` |  |
| `itemporttagsdictionary` | 1 | 1 | `ItemPortTagsDictionary` |  |
| `kaboos_derelictships.json` | 1 | 1 | `StarMapObject` |  |
| `lightamplification_aegs.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_anvl.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_argo.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_banu.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_cnou.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_crus.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_drak.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_espr.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_gama.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_grey.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_krig.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_misc.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_mrai.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_orig.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_rsi.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_vncl.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `lightamplification_xnaa.json` | 1 | 1 | `SCItemLightAmplification` |  |
| `longtermpersistence` | 1 | 1 | `LongTermPersistenceGlobalParams` |  |
| `missionfailureconditions` | 1 | 1 | `MissionFailConditionsList` |  |
| `player` | 1 | 1 | `EntityClassDefinition` |  |
| `playerchoicemenuitems` | 1 | 1 | `PlayerChoiceMenuItems` |  |
| `playergroupmanager` | 1 | 1 | `PlayerGroupManagerGlobalParams` |  |
| `playerspeedthrottle` | 1 | 1 | `LocalPlayerSpeedThrottleComponent` |  |
| `playertoplayercommscallglobalparams` | 1 | 1 | `PlayerToPlayerCommsCallGlobalParams` |  |
| `playertrade` | 1 | 1 | `PlayerTradeGlobalParams` |  |
| `posturedatabase` | 1 | 1 | `PostureDatabase` |  |
| `refinerynotificationconfiguration` | 1 | 1 | `RefineryNotificationConfiguration` |  |
| `rentalnotificationparams` | 1 | 1 | `RentalNotificationParams` |  |
| `reputationvaluesettings` | 1 | 1 | `ReputationValueSettings` |  |
| `rsi_polaris_kaboos_exterior.json` | 1 | 1 | `EntityClassDefinition` |  |
| `scandisplayinstanceparams` | 1 | 1 | `ScanDisplayInstanceParams` |  |
| `scuttableshapedefinition` | 1 | 1 | `SCuttableShapeDefinition` |  |
| `seatcdikconfigs` | 1 | 1 | `SeatUserActorCDIKRecord` |  |
| `sgeometryviewdistanceratiocategories` | 1 | 1 | `SGeometryViewDistanceRatioCategories` |  |
| `sglobalchargedrainbeamparams` | 1 | 1 | `SGlobalChargeDrainBeamParams` |  |
| `sglobalcrosshairparams` | 1 | 1 | `SGlobalCrosshairParams` |  |
| `sglobalelectronparams` | 1 | 1 | `SGlobalElectronParams` |  |
| `sglobalhealingbeamparams` | 1 | 1 | `SGlobalHealingBeamParams` |  |
| `sglobalhitbehaviorparams` | 1 | 1 | `SGlobalHitBehaviorParams` | [damage-health](damage-health.md) |
| `sglobaltractorbeamparams` | 1 | 1 | `SGlobalTractorBeamParams` |  |
| `sloadoutassortment` | 1 | 1 | `SLoadoutAssortment` |  |
| `socinstancerulesconfig` | 1 | 1 | `SOCInstanceRulesConfig` |  |
| `soo2_instancetransitionplatform.json` | 1 | 1 | `MissionLocationTemplate` |  |
| `soo2_intro.json` | 1 | 1 | `ContractTemplate` |  |
| `soo2_test.json` | 1 | 1 | `SOCInstanceRulesConfig` |  |
| `sreputationglobalcontextbbparams` | 1 | 1 | `SReputationGlobalContextBBParams` |  |
| `unifiedshakeparams` | 1 | 1 | `SUnifiedShakeParamsRecord` |  |
| `unittest.unittesta.json` | 1 | 1 | `UnitTest` |  |
| `unittest.unittestb.json` | 1 | 1 | `UnitTest` |  |
| `vendingmachine_2.json` | 1 | 1 | `EntityClassDefinition` |  |
| `weaponarmodifiers` | 1 | 1 | `WeaponARModifier` |  |
| `zerogtraversalgraph` | 1 | 1 | `ZeroGTraversalGraph` |  |
