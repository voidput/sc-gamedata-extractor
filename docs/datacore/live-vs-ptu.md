---
title: LIVE 4.10.201.48085 vs PTU 5.0.202.46035
tags: [docs, datacore]
updated: 2026-11-27
---

# LIVE 4.10.201.48085 vs PTU 5.0.202.46035

What differs between the two installed builds across the whole DataCore, from `scripts/dcb_census.py diff`. It compares structure and value sets, not individual records: a field appears in the last table when the set of values it takes (or, for a field with many values, its numeric range) is different on PTU. A balance change that moves one item inside an unchanged range does not show here; `make changes` and `make notes` cover [per-item changes for the published datasets](../datasets/README.md#what-a-published-tag-contains).

Reading the last table: for a field with few distinct values the columns list the values found on one build only (so "—" on the LIVE side means PTU only added values). Presentation structs (audio, UI canvases, cameras, animation, colours), pointers, GUIDs and paths are left out of that table; 230 such rows were dropped. Fire-relevant differences are called out in [fire](fire.md), and each [system note](README.md#system-notes) has its own LIVE vs PTU section.

## Headlines

- PTU has 2,906 more records (63,440 → 66,346) and 91 more struct types (5,026 → 5,117: 101 new, 10 removed).
- New record folders: `autospawn` (188), `npcpool` (340), `factionidentity` (13), `hcdgrouppreset` (11), `starmappreset` (3). NPC population is being moved onto archetypes and pools (`NPCArchetype`, `NPCClassPool`, `AutoSpawn*`, `CrewData.npcArchetype`).
- Missions gain location matching by class, function and size (`MissionLocationClass/Function/Size`, 21 `LocationCondition_*` structs, `LocationComponentParams.locationClass`), scoped contracts (`ContractScope_Item`, `LocalContractGeneratorParams`) and mission boards (`MissionBoardType_Career/Notice`, `EntityComponentMissionBoardUIProvider`).
- Loot gains themes (`LootThemeRecord`, `LootConstraints.themes`, `LootV3SecondaryChoicesLayer`) and loses the multi-layer secondary-choice records.
- Item recovery (claim, delivery, repair timers and costs) is restructured: thirteen flat fields on `ItemRecoveryEconomyParams` are replaced by `cooldownParams`, `deliveryParams`, `repairParams`.
- Crafting gains time modifiers (`CrafterComponentParams.baseCraftingTime`, `modifiers`, `CraftingModifierType_Time`).
- Mining gains `MiningGlobalParams.compositionMassMultiplier`.
- [Rooms](rooms-atmosphere.md#live-vs-ptu): `SEntityComponentRoomConnectorParams.rotation` is new, hazard area shapes gain `positionParams`, and every [thruster's temperature block](item-resource-network.md#thrusters) switches `useParentRoomOccupant` to true (1,486 records).
- [Flight](quantum-flight.md#live-vs-ptu): `SCOptionalThrustParams` is gone.
- [Explosions reach further](damage-health.md#live-vs-ptu): `ExplosionParams` radii top out at 2,000 m on PTU against 250 m on LIVE.

## Record folders

| Folder | LIVE | PTU |
|---|---|---|
| `actor` | 2511 | 2905 |
| `actorhealthcomponent` | 51 | 53 |
| `actorstatuscomponent` | 27 | 36 |
| `ammoparams` | 249 | 256 |
| `audio` | 672 | 687 |
| `autospawn` | 0 | 188 |
| `character` | 511 | 513 |
| `characternamedata` | 43 | 44 |
| `communicationname` | 1773 | 1777 |
| `contracts` | 661 | 794 |
| `crafting` | 1966 | 2068 |
| `crewmanifest` | 58 | 68 |
| `curves` | 32 | 31 |
| `densityclasses` | 34 | 35 |
| `entities` | 27679 | 28547 |
| `factionidentity` | 0 | 13 |
| `factions` | 137 | 179 |
| `gamemode` | 54 | 51 |
| `harvestable` | 901 | 908 |
| `hcdgrouppreset` | 0 | 11 |
| `interactionconditions` | 102 | 103 |
| `inventorycontainers` | 600 | 598 |
| `lawsystem` | 249 | 264 |
| `loadoutkits` | 426 | 705 |
| `lootgeneration` | 528 | 572 |
| `mining` | 307 | 309 |
| `missiondata` | 2476 | 2718 |
| `musiclogic` | 95 | 96 |
| `npcpool` | 0 | 340 |
| `reputation` | 530 | 543 |
| `roomsystem` | 220 | 230 |
| `scitemmanufacturer` | 1240 | 1243 |
| `starmappreset` | 0 | 3 |
| `tacticalquery` | 273 | 275 |
| `tintpalettes` | 2490 | 2562 |
| `transportsystem` | 62 | 65 |
| `ui` | 5941 | 6011 |
| `vehicle` | 76 | 77 |
| `weaponproceduralrecoil` | 96 | 98 |

## Struct types only on PTU

- `AutoSpawn` (44; autospawn)
- `AutoSpawnArchetype` (42; autospawn)
- `AutoSpawnData` (44; autospawn)
- `AutoSpawnTargetClass` (2; autospawn)
- `AutoSpawns` (37; autospawn)
- `AutoSpawnsDataRef` (63; autospawn)
- `BindingsOperations_StringFromIntegerSwitchFontStyle` (2; ui)
- `BindingsOperations_StringFromStringCanvas` (3; ui)
- `Condition_AudioIntensityHeard` (1; aimotive)
- `Condition_Stance` (14; aimotive)
- `Condition_TargetIsShip` (1; aimotive)
- `Condition_TargetReachable` (1; aimotive)
- `ContractScopeGlobalParams` (1; missiondata)
- `ContractScope_Item` (7; missiondata)
- `CraftingModifierCondition_BlueprintCategory` (2; entities)
- `CraftingModifierParams` (2; entities)
- `CraftingModifierType_Time` (2; entities)
- `EncounterIndex` (105; autospawn)
- `EncounterIndexEntry` (398; autospawn)
- `EncounterPresetWeight` (13; factionidentity)
- `EntityComponentMissionBoardUIProvider` (24; entities)
- `FactionIdentity` (14; factionidentity, autospawn)
- `GameplayTrigger_Executor_SetInteractionState_ByTag` (12; entities)
- `GameplayTrigger_TargetType_ItemPortName` (30; entities)
- `GameplayTrigger_TargetType_TraversalTargetPath` (1; entities)
- `GeometryBaseHierarchicalData` (11; hcdgrouppreset)
- `HaulingOrder_CollectOnly` (9; contracts)
- `HierarchicalContextualDataPresetRecord` (11; hcdgrouppreset)
- `InteractionConditionEntityIsInAtmosphere` (1; interactionconditions)
- `InteractionConditionEntityIsInZeroG` (1; interactionconditions)
- `ItemRecoveryCondition_EntityClass` (2; entitlementpolicies)
- `ItemRecoveryCooldownParams` (1; entitlementpolicies)
- `ItemRecoveryDeliveryTimeParams` (1; entitlementpolicies)
- `ItemRecoveryRepairParams` (1; entitlementpolicies)
- `LifetimeOverrideHierarchicalData` (11; hcdgrouppreset)
- `LightningTargetMode_InternalPlanet` (2; roomsystem)
- `LocalContractGeneratorParams` (49; contracts)
- `LocationCondition_DifferentScope` (15; contracts)
- `LocationCondition_ExcludedFactionHostility` (573; contracts)
- `LocationCondition_ExcludedLocationFunction` (1; contracts)
- `LocationCondition_ExcludedLocationFunctions` (48; contracts)
- `LocationCondition_ExcludedLocationSize` (3; contracts)
- `LocationCondition_ExcludedLocationSizes` (77; contracts)
- `LocationCondition_NotLocation` (143; contracts)
- `LocationCondition_NotLocations` (116; contracts)
- `LocationCondition_RequiredFactionHostility` (135; contracts)
- `LocationCondition_RequiredLocationClass` (337; contracts)
- `LocationCondition_RequiredLocationClasses` (240; contracts)
- `LocationCondition_RequiredLocationFunction` (68; contracts)
- `LocationCondition_RequiredLocationFunctions` (170; contracts)
- `LocationCondition_RequiredLocationSize` (23; contracts)
- `LocationCondition_RequiredLocationSizes` (89; contracts)
- `LocationCondition_SameScope` (35; contracts)
- `LocationFactionContextData` (11; hcdgrouppreset)
- `LocationLootGenerationContextData` (11; hcdgrouppreset)
- `LootSubThemeModifier_Ignore` (14; lootgeneration)
- `LootThemeRecord` (51; lootgeneration)
- `LootThemeSelector_Tags` (25; lootgeneration, hcdgrouppreset)
- `LootTheme_Manual` (51; lootgeneration)
- `LootV3SecondaryChoicesLayer` (28; lootgeneration)
- `MissionBoardType_Career` (20; entities)
- `MissionBoardType_Notice` (4; entities)
- `MissionFlowAction_MultipleActions` (2; contracts)
- `MissionFlowAction_PickRandomAction` (14; contracts)
- `MissionLocationClass` (9; missiondata)
- `MissionLocationClasses` (1; missiondata)
- `MissionLocationFunction` (15; missiondata)
- `MissionLocationFunctions` (1; missiondata)
- `MissionLocationSize` (5; missiondata)
- `MissionLocationSizes` (1; missiondata)
- `MissionPropertyValue_AutoSpawns` (59; contracts)
- `MissionPropertyValue_ScopedLocation` (969; contracts)
- `MissionRandomActionEntry` (28; contracts)
- `ModuleLocationEntitiesAcquiringStrategy_AllSuitable` (19; missiondata)
- `ModuleLocationEntitiesAcquiringStrategy_ExactCount` (39; missiondata)
- `ModuleSpawnedEntities_NPC` (2; missiondata)
- `NPCArchetype` (27; npcpool)
- `NPCArchetypeWeight` (46; autospawn)
- `NPCClassPool` (314; npcpool, autospawn)
- `NPCClassPoolEntry` (455; npcpool, autospawn)
- `NPCIdentityToArchetype` (324; npcpool)
- `RegenerateKeypadCodeGameplayTrigger` (2; entities)
- `SEntityAttachableParentContext` (12; entities)
- `SEntityComponentBlendedSmoothingTerrainModifierParams` (1; entities)
- `SEntityComponentMissionLocationMetadataParams` (3; entities)
- `SEntityComponentNavPointMetadataParams` (3; entities)
- `SEntityItemportContext` (5; entities)
- `SItemExpiryStateModifier` (1; entities)
- `SOffsetPositionParams` (1; entities)
- `SRootPositionParams` (37; entities)
- `ScheduleAreaAssignment` (1; autospawn)
- `ShipTrafficComponentParams` (1; entities)
- `SpawnClosetSearchOptions_Tags` (20; contracts)
- `StarMapPreset` (3; starmappreset)
- `StarMapPresetDisplaySettings` (3; starmappreset)
- `StarMapPresetRadarSettings` (3; starmappreset)
- `StarMapPresetVisibilitySettings` (3; starmappreset)
- `TimeValue_LongSeconds` (1; densityclasses)
- `TransportVehicleAccessInterface` (1; transportsystem)
- `WeatherEffects_Atmosphere_PlanetRain` (5; roomsystem)
- `WeatherEffects_Atmosphere_PlanetSnow` (3; roomsystem)

## Struct types only on LIVE

- `LootV3SecondaryChoicesMultiLayerRecord` (15; lootgeneration)
- `LootV3SecondaryChoicesRecordRef_MultiLayer` (377; harvestable, actor)
- `SCOptionalThrustParams` (2142; entities)
- `SEAGlobalEventLoadouts` (3; gamemode)
- `SEntityComponentManagedEntityRegionParams` (1; entities)
- `SEntityComponentManagedEntityZoneParams` (1; entities)
- `SecurityClearanceTokenData_Instance` (1; lawsystem)
- `SurfaceRaindrops_Occluder` (1798; entities, transitsystem)
- `WeatherEffects_Atmosphere_MultiPropertyValue` (2; roomsystem)
- `WeatherEffects_Atmosphere_Property` (4; roomsystem)

## Fields added or removed

| Struct | Added on PTU | Removed on PTU |
|---|---|---|
| `AmmoParams` | `impactAIStimulusDistance` |  |
| `AttentionTargetComponentParams` | `recentTargetMemoryDuration` |  |
| `BlueprintPoolRecord` | `blueprintPoolDisplayName`, `useFirstElementAsDisplayName` |  |
| `ContractAvailability` | `missionBoardAvailability` |  |
| `ContractGeneratorHandler_Career` | `localGeneratorParams` |  |
| `ContractGeneratorHandler_Legacy` | `localGeneratorParams` |  |
| `ContractGeneratorHandler_LinearSeries` | `localGeneratorParams` |  |
| `ContractGeneratorHandler_List` | `localGeneratorParams` |  |
| `ContractGeneratorHandler_PVPBountyDef` | `localGeneratorParams` |  |
| `ContractGeneratorHandler_ServiceBeacon` | `localGeneratorParams` |  |
| `ContractGeneratorHandler_TutorialSeriesDef` | `localGeneratorParams` |  |
| `ContractResult_CompletionTags` | `splitPointsForParty` |  |
| `CrafterComponentParams` | `baseCraftingTime`, `modifiers` |  |
| `CrafterUIProviderComponentParams` | `description` |  |
| `CrewData` | `npcArchetype` |  |
| `EntityComponentSpawnClosetRoomParams` | `autoSpawnsRecords` |  |
| `FactionReputation` | `background`, `description`, `guildBanner`, `missionBoardLogo` |  |
| `HarvestDespawnTimerParams` | `useDespawnBehaviour` |  |
| `ItemRecoveryEconomyParams` | `cooldownParams`, `deliveryParams`, `repairParams` | `aUECperSecond`, `baseDeliveryTime`, `baseReclaimTime`, `defaultLoadoutCooldownMultiplier`, `defaultLoadoutDeliveryTimeMultiplier`, `defaultLoadoutExpeditedDeliveryTimeMultiplier`, `deliverySecondsPerAUEC`, `expeditedDeliverySecondsPerAUEC`, `flatMinimumDeliveryTimerSeconds`, `scalingPriceFloor`, `vehicleChassisRepairCostMultiplier`, `vehicleComponentRepairCostMultiplier`, `vehicleRepairMissingItemCostMultiplier` |
| `ItemRecoveryOverrideGroupDef` |  | `flatMinimumDeliveryTimerSecondsMultiplier` |
| `KioskInteractionEntityComponentParams` | `disallowLookAway`, `supportWalkToAlignInVR` | `blockLookInputs` |
| `LocationComponentParams` | `locationClass` | `shapeLinkName` |
| `LocationMissionLimit` |  | `dependentChildTags`, `dependentParentTags` |
| `LocationResourceSlot` | `numberOfResourceSlotsPerEntity` | `resourceSlotTag` |
| `LootConstraints` | `themes` |  |
| `LootGenerationGlobalParams` | `themeCategoryOrdering` |  |
| `LootV3SecondaryChoiceEntry` | `subThemeModifier` |  |
| `MiningGlobalParams` | `compositionMassMultiplier` |  |
| `MissionLocationData` | `locationClass`, `locationFunction`, `locationSize` |  |
| `MissionPropertyValue_Location` |  | `logErrorOnSearchFail` |
| `MissionPropertyValue_Locations` |  | `logErrorOnSearchFail` |
| `ModuleDeclaration` | `declaredObjectives` |  |
| `ModuleLocationEntities_Static` | `_Pointer_`, `acquiringStrategy` |  |
| `MusicLogicConfig` | `debugSwitches`, `isTrespassingParameter` |  |
| `ProceduralPlanetAudioData` | `firstRoomIsPlanetRoomNotIncludingShipsRtpc`, `firstRoomIsPlanetRoomOrVehicleRoomRtpc` |  |
| `RadarOptionParams` | `allowFPSPingWave` |  |
| `SActorAnimationComponentParams` | `stateMachineMannequinTags` |  |
| `SBoxHazardAreaShapeParams` | `positionParams` |  |
| `SCEntranceItem` | `optionalItemPortName` |  |
| `SCharacterCustomizerControlParams` | `vrZoomedInStereoStrength`, `vrZoomedOutStereoStrength` |  |
| `SCommentEntityParams` | `framed` |  |
| `SDetachItemGameplayTrigger` | `impulseStrengthVariance` |  |
| `SEntityComponentRoomConnectorParams` | `rotation` |  |
| `SItemDefinition` | `attachAxesToAlign` |  |
| `SItemPortDef` | `attachAxesToAlign` |  |
| `SLinkedInteractionStateChangedStateModifier` | `elseState` |  |
| `SNavPointObjectMetadataParams` |  | `allowHierarchyDuplicates`, `saveToLocalPlayerObjectDataBank` |
| `SReputationStandingParams` | `missionBoardIcon` |  |
| `SSCRadarContactProperites` | `taggedEmissionModifierParams` |  |
| `SSalvageRepairCardParams` |  | `attachPointLerpSpeed` |
| `SSphereHazardAreaShapeParams` | `positionParams` |  |
| `STractorBeamHoloVisualParams` | `defaultAttachAxesToAlign` |  |
| `SUsableEnterTransitionParams` | `holsterAll` |  |
| `SpawnDescription_Ship` | `crewInheritsLocationFaction` |  |
| `StarMapAmenityTypeEntry` | `requiredEntity` |  |
| `StarMapObject` | `skipCollisionCheckIfInArrivalRadius` |  |
| `SubHarvestableConfig` | `lootThemes` |  |
| `SubHarvestableMultiConfig` | `lootThemes` |  |
| `SubsumptionComponentParams` | `tokenRuleConfig` |  |
| `SurfaceRaindropsComponentParams` |  | `occluderSettings` |
| `SurfaceRaindrops_Override` |  | `useFlatVisor` |
| `TransportCarriageParams` |  | `responsive`, `reverseDirectionWithSpline` |
| `TransportManagerParams` | `looping` | `reservationTime` |
| `TransportNavSplineParams` |  | `invertForward` |
| `UIBuildingBlocksEntityComponentParams` | `forceApplyDefaultStyle` |  |
| `WeatherEffects_Atmosphere_PropertyValue` |  | `causesPuddles` |

## Fields whose value set or range changed

| Struct.field | LIVE only | PTU only |
|---|---|---|
| `AIBossPhase.phaseName` | — | Phase1, Phase4 |
| `AIDynamicCoverSurfaceComponentParams.enable` | — | true |
| `AIMotiveAction.conditions` | — | null |
| `AIMotiveAction.priority` | 999 | 200, 24, 50, 65, 70, 74, 75, 90 |
| `ActorStatData.initialValue` | range -300.0..9999999.0 | range -300.0..17640000.0 |
| `ActorStatData.maximumStatValue` | range 0.0..9999999.0 | range 0.0..17640000.0 |
| `AmmoParams.lifetime` | range 0.8..16.0 | range 0.0..16.0 |
| `AtmosphereStateTemplateInternal.pressure` | range 0.0..3.0 | range 0.0..7.0 |
| `AtmosphericFlightEffects.maxAtmosphericPressure` | 1.0 | 0.8 |
| `BlueprintRewards.blueprintPool` | — | null |
| `BuildingBlocks_BooleanIntegerPair.second` | — | 0 |
| `BuildingBlocks_ComponentCheckboxButton.toggleActivationEvent` | — | Down |
| `BuildingBlocks_ComponentCustomButton.parent` | null | — |
| `BuildingBlocks_ComponentGeneralButtonSecondary.styleTags` | null | — |
| `BuildingBlocks_ComponentLabelProperties.anchorToParentY` | — | 0.0 |
| `BuildingBlocks_FieldModifierInteger.value` | — | 123, 312578, 666534, 720533, 768412, 89345, 9459 |
| `BuildingBlocks_IntegerFromBooleanConditionDef.defaultValue` | — | -1 |
| `BuildingBlocks_Interactions.onLeftClick` | — | null |
| `BuildingBlocks_PreviewSceneAugmentedRealityRtt.cardsUseStageRadius` | — | false |
| `BuildingBlocks_RadialTransform.polyResolution` | — | 135 |
| `BuildingBlocks_SvgFill.containPositionX` | — | 0.58 |
| `BuildingBlocks_SvgFill.playhead` | — | 0.17 |
| `BuildingBlocks_TRBL.left` | range -30.0..150.0 | range -30.0..200.0 |
| `BuildingBlocks_TagLocalizedPair.first` | — | null |
| `BuildingBlocks_TagTagPair.first` | — | null |
| `BuildingBlocks_TimingFunctionSteps.numSteps` | — | 16, 5, 6 |
| `BuildingBlocks_WidgetCircle.startAngle` | range 0.0..349.0 | range 0.0..359.0 |
| `BulletImpulseFalloffParams.minDistance` | — | 0.05 |
| `BulletProjectileParams.impactRadius` | — | 100.0 |
| `BulletProjectileParams.minImpactRadius` | — | 50.0 |
| `CareerContract.maxStanding` | — | null |
| `CommunicationVariationRules.lookAtTarget` | — | true |
| `CommunicationVariationRules.timeout` | — | 1.0 |
| `Condition_Cooldown.duration` | — | 30.0, 45.0, 60.0 |
| `Condition_Cooldown.startsReady` | — | false |
| `Condition_HPThreshold.threshold` | — | 0.4, 0.6, 0.91 |
| `Condition_PerceivedHostilesInRange.halfAngle` | — | 120.0 |
| `Condition_PerceivedHostilesInRange.maximumRange` | — | 1000.0 |
| `Condition_SharedTimer.duration` | — | 20.0, 30.0, 60.0, 90.0 |
| `Condition_SharedTimer.timerName` | — | DivesCooldown, FlakCooldown, MultiAttackSharedTimer |
| `Condition_TimeSinceSpawn.timerDuration` | 600.0 | 120.0 |
| `ContractResults.contractResults` | — | null |
| `ContractStringParam.param` | TitleHUD | — |
| `ContractTemplate.modifiers` | — | null |
| `CraftingCost_Resource.minQuality` | 900 | — |
| `DamageInfo.DamageDistortion` | range 0.0..12500.0 | range 0.0..5000000.0 |
| `DamageInfo.DamageThermal` | — | 20.0 |
| `DamageResistanceEntry.Threshold` | — | 0.01 |
| `DataSetMatchCondition_SpecificItemsDef.items` | — | null |
| `Date.year` | — | 2027 |
| `EAPhaseObjectiveComponentDef.phase` | 0 | — |
| `EntityEffectSystem_LightTagEffect.maxShadowCastDistance` | — | 8.0 |
| `EntityEffectSystem_LightTriggerEffect.viewDistanceRatio` | — | 20 |
| `EntityEffectSystem_LightType_AreaLight.fovAngle` | — | 120.0 |
| `EntityTemperature.useParentRoomOccupant` | — | true |
| `ExplosionParams.effectScaleMax` | — | 1.5 |
| `ExplosionParams.effectScaleMin` | — | 1.5 |
| `ExplosionParams.holeSize` | — | 25.0 |
| `ExplosionParams.maxPhysRadius` | range 0.0..250.0 | range 0.0..2000.0 |
| `ExplosionParams.maxRadius` | range 0.0..250.0 | range 0.0..2000.0 |
| `ExplosionParams.minPhysRadius` | range 0.0..250.0 | range 0.0..1000.0 |
| `ExplosionParams.minRadius` | range 0.0..250.0 | range 0.0..1000.0 |
| `ExplosionParams.soundRadius` | — | 2000.0, 4000.0 |
| `ExplosionParams.terrainHoleSize` | — | 25.0 |
| `FactionReputation.GEID` | range 199998949472..199999007081 | range 199998949472..199999077545 |
| `GameplayTriggerConditionCheckStateOther.stateName` | — | Completed |
| `GameplayTriggerConditionCheckStateOther.stateTypeName` | — | CodeState |
| `GameplayTrigger_Executor_ActivateInteraction_ByName.interactionName` | — | CloseConsole, SetNotWorkingState, SetWorkingState |
| `GameplayTrigger_Executor_SetInteractionState_ByName.stateName` | — | Break, On |
| `GameplayTrigger_Executor_SetInteractionState_ByName.stateTypeName` | — | Functional, InputPower |
| `GameplayTrigger_TargetType_EntityReference.optionalTarget` | true | — |
| `GameplayTrigger_TargetType_Filtered.optionalTarget` | — | true |
| `GlobalAerodynamicTrailSettings.maximumAngleOfAttack` | 90.0 | 0.0 |
| `GlobalAerodynamicTrailSettings.maximumRollVelocity` | 12.0 | 0.0 |
| `GlobalAerodynamicTrailSettings.speedInfluence` | 1.7 | 2.0 |
| `HarvestConditionDamageMap.damageRatio` | 0.5 | — |
| `HarvestConditionHealth.healthRatio` | 0.5 | — |
| `HarvestConditionMovement.distance` | — | 25.0, 50.0, 75.0 |
| `HarvestDespawnTimerParams.despawnTimeSeconds` | — | 3600 |
| `HarvestableParams.allowAutoRespawning` | — | false |
| `HarvestableTagListTagEditor.tags` | — | null |
| `Hauling_EntityClassList.entityClassList` | null | — |
| `HazardComponentParams.falloffStartRadius` | — | 50.0 |
| `HazardComponentParams.ignoreShields` | — | false |
| `ImpactForceResistance.impactForceResistance` | 0.6925 | 0.4, 0.6, 0.8 |
| `InventoryContainerItemTypeFilter.itemSubTypes` | — | Mission |
| `ItemPreview_TurntableOverride.itemTypes` | — | Char_Clothing_Liner |
| `ItemRecoveryCondition_ItemType.subType` | Vehicle_GroundVehicle, Vehicle_PowerSuit, Weapon | — |
| `ItemRecoveryEconomyParams.globalBrickTimer` | 10.0 | 60.0 |
| `ItemRecoveryEconomyParams.maxExpeditedClaimCostMultiplier` | 0.0003 | 0.006 |
| `ItemRecoveryEscalatingClaimsParams.escalatingClaimChainLimit` | 1 | 5 |
| `ItemRecoveryEscalatingClaimsParams.escalatingClaimCostMultiplier` | 1.0 | 1.75 |
| `ItemRecoveryEscalatingClaimsParams.escalatingDeliveryTimerMultiplier` | 1.0 | 1.5 |
| `ItemRecoveryEscalatingClaimsParams.escalationTimerMultiplier` | 1.0 | 2.4 |
| `ItemRecoveryOverrideGroupDef.claimCostMultiplier` | 0.6 | — |
| `ItemRecoveryOverrideGroupDef.maxExpediteCostMultiplier` | 0.6 | — |
| `ItemResourceNetworkDefaultPowerDistributionParams.poolDefaultEngines` | 0.5 | 0.2 |
| `ItemResourceNetworkDefaultPowerDistributionParams.poolDefaultShields` | 0.5 | 0.2 |
| `ItemResourceNetworkDefaultPowerDistributionParams.poolDefaultWeapons` | 0.5 | 0.2 |
| `ItemResourceNetworkDefaultPowerDistributionParams.powerDistCoolerMin` | 0.5 | 0.2 |
| `ItemResourceNetworkDefaultPowerDistributionParams.powerDistPoolsProportion` | 0.5 | 0.2 |
| `ItemSuitArmorSignatureParams.signatureReductionWeighted` | 46.6 | — |
| `KioskInteractionEntityComponentParams.FOVHaltDistanceMax` | — | 0.02 |
| `KioskInteractionEntityComponentParams.inActivityTimer` | — | 240.0 |
| `LawSystemGlobalSettings.trespassWarningSeconds` | 7.0 | 5.0 |
| `LawSystemGlobalSettings.trespassWarningSecondsInPrivateProperty` | — | 5.0 |
| `LightFadeParams.maxDistance` | — | 10000.0, 1200.0, 200.0, 3000.0, 60.0 |
| `LightFadeParams.maxFade` | — | 200.0, 300.0, 50.0 |
| `LightFadeParams.minDistance` | — | 100.0 |
| `LightFadeParams.minFade` | — | 50.0 |
| `LightFlareParams.flareScale` | — | 0.25 |
| `LightGroupParams.useRandomDelayId` | — | true |
| `LightProjectorParams.FOV` | — | 10.0, 130.0, 155.0 |
| `LightSizeParams.bulbRadius` | — | 0.02, 1.0 |
| `LightStateParams_Aux.presetTag` | — | off, off_mast, quick, quick_delay, slow |
| `LightStateParams_Aux.temperature` | — | 1000.0 |
| `LightStateParams_Cinematic.intensity` | — | 0.0 |
| `LightStateParams_Default.intensity` | — | 30.0 |
| `LightStateParams_Default.presetTag` | — | delay_slow, on_mast, quick_delay, slow |
| `LightStateParams_Default.temperature` | — | 12000.0, 15000.0, 9000.0 |
| `LightStateParams_Emergency.intensity` | — | 0.0, 0.5 |
| `LightStateParams_Emergency.presetTag` | — | quick_delay, slow |
| `LightStateParams_Emergency.temperature` | — | 1000.0, 1200.0, 12000.0, 1500.0 |
| `LightStateParams_Off.presetTag` | — | off |
| `LightningTargetMode_Internal.strikeReferenceVolumeSize` | 1000 | — |
| `LocationEntityType_DeliveryTarget.type` | Freight_Entity | Freight_Resource |
| `LocationResourceSlot.autoConsumeIfPlayerAtLocation` | — | false |
| `LootArchetypeV3Entry.weight` | — | 0.2, 14.0, 15.0, 28.0, 35.0, 50.0 |
| `LootConstraints.chanceToGenerate` | — | 0.01, 0.5 |
| `LootTableOptionalDataV3_ChanceToExist.chanceToExist` | — | 0.12 |
| `LootTableV3Entry.optionalData` | — | null |
| `LootTableV3Entry.weight` | — | 20.0, 3.0, 80.0, 85.0 |
| `LootV3SecondaryChoiceEntry.weight` | — | 0.25, 0.5, 9.0 |
| `LootV3SecondaryChoicesRecordRef_SingleLayer.singleLayerRecord` | — | null |
| `Marker_AbilityProximityVisibility.visibilityDistance` | — | 50.0 |
| `MineableExplosionParams.defaultVolume` | — | 707.0 |
| `MiningGlobalParams.absorbableVolumeThreshold` | — | 40.0 |
| `MiningGlobalParams.cSCUPerVolume` | — | 7.61 |
| `MiningGlobalParams.decayPerMass` | — | 1.45 |
| `MiningGlobalParams.defaultMass` | — | 1.0 |
| `MiningGlobalParams.powerCapacityPerMass` | — | 1.0, 72.5 |
| `MiningGlobalParams.resistanceCurveFactor` | — | 0.01 |
| `MissileLockReticleSegmentDef.anchorX` | 0.10309, 0.18487, 0.27212, 0.29849, 0.56019, 0.63337, 0.81378, 0.82607 | 0.123, 0.5, 0.9 |
| `MissileLockReticleSegmentDef.anchorY` | 0.11458, 0.16667, 0.26112, 0.52979, 0.55669, 0.76355, 0.76714, 0.86888 | 0.11, 0.505, 0.52, 0.895 |
| `MissileLockReticleSegmentDef.heightRatio` | 0.06262, 0.18118, 0.18864, 0.21368, 0.24335, 0.35776, 0.50966, 0.68536 | 0.23, 0.64, 0.67 |
| `MissileLockReticleSegmentDef.widthRatio` | 0.20158, 0.25068, 0.27228, 0.33899, 0.34309, 0.34714, 0.55608, 0.59808 | 0.23, 0.64, 0.65 |
| `MissionFlowCondition_TokenState.tokenState` | — | Active, NotStarted |
| `MissionPropertyValueOption_Integer.weighting` | — | 2.0 |
| `MissionRandomPhaseEntry.probability` | — | 0.0, 0.1, 0.2, 0.5, 0.8, 0.9, 1.0 |
| `ModuleLocationEntities_Static.debugName` | — | DiagnosticsTerminal, EntitesToAttack, Equipment, GasTanks, Generators, Landing_Tagpoint, Location_Tagpoint, MunitionsCache |
| `MotiveParameter_Float.value` | 60.0 | 20.0, 6.0 |
| `MotiveParameter_Int.value` | 6 | 3, 5 |
| `MotiveParameter_TacticalQuery.value` | — | null |
| `ObjectiveHandler_Local.travelRadiusKM` | — | 0.2 |
| `PersonalThoughtContextualActionsMenu.enabledActionMaps` | — | seat_general |
| `ProjectileDetonationParams.destructDelay` | — | 1.0 |
| `QuantityRange_Linear.max` | — | 100, 11, 23, 55, 6 |
| `QuantityRange_Linear.min` | — | 100, 17, 45, 7 |
| `ResourceNetworkParams.shipDestructionHealthThreshold` | — | 1.22 |
| `SActorForceReactionBlockConfig.directStaggerDisableDuration` | — | 1.5, 2.5, 3.5, 5.0 |
| `SActorForceReactionBlockConfig.indirectStaggerDisableDuration` | — | 1.5, 2.5, 3.5, 5.0 |
| `SActorForceReactionHeadRecoilConfig.rollADSZoomScaleFactor` | — | 1.0 |
| `SActorForceReactionImpulseAccumulationConfig.accumulationFraction` | — | 0.78, 0.8, 0.83, 0.85, 0.88 |
| `SActorForceReactionImpulseAccumulationConfig.cooldown` | — | 2.0, 3.0, 4.0, 5.0, 6.0 |
| `SActorForceReactionImpulseAccumulationConfig.decay` | — | 3.0, 3.5 |
| `SActorForceReactionLimitDef.headRecoilMaxAngleRoll` | — | 1.5 |
| `SActorForceReactionsDef.bulletImpulseScale` | — | 0.72, 0.82, 0.95, 1.15, 1.5 |
| `SAnalyticsEvent.eventName` | — | OrbageddonLaser |
| `SAnalyticsEvent.thisEntityNameField` | — | Laser |
| `SArchetypeAssetEntityDef.debugName` | — | Hair_04, Hair_18, Hair_20, Hair_39 |
| `SAttachmentImplementationBone.jointName` | — | anim_strut, anim_surveyance_spin, mesh_antenna_light, mesh_light_1, mesh_light_antenna, mesh_light_arm_top, mesh_light_back, mesh_light_wing_left |
| `SBeamEffectParams.multiSplineOffset` | — | 500.0 |
| `SCEquipableParams.itemPort` | bacpac | Headwear, Liner_ItemPort, Torso_2 |
| `SCItemClothingPortVisibilityConditionParams.ActiveTags` | null | — |
| `SCItemClothingRadiationResistanceParams.MaximumRadiationCapacity` | — | 50.0 |
| `SCItemClothingRadiationResistanceParams.RadiationDissipationRate` | — | 5.0 |
| `SCItemFlashlightParams.helperName` | helm_1st_flashlight_override | — |
| `SCItemLandingDockControllerParams.allowReverseDockingRequest` | — | true |
| `SCItemMissileRackParams.rackTag` | slot_01 | — |
| `SCItemShieldGeneratorParams.DamagedRegenDelay` | range 2.92..9.34 | range 4.4..14.0 |
| `SCItemShieldGeneratorParams.DownedRegenDelay` | range 5.83..18.7 | range 8.2..26.2 |
| `SCItemShieldGeneratorParams.MaxShieldHealth` | 10000.0, 100000.0, 10560.0, 105600.0, 1056000.0, 1920.0, 194400.0, 2112000.0 | 10138.0, 10560000.0, 1080000.0, 120000.0, 126720.0, 19008000.0, 1944000.0, 2246.0 |
| `SCItemShieldGeneratorParams.MaxShieldRegen` | range 228.0..232320.0 | range 296.4..290400.0 |
| `SCItemSuitArmorParams.actorAimLimits` | null | — |
| `SCItemSuitArmorParams.hitEffectLibName` | (null) | — |
| `SCItemSuitArmorParams.remoteHitEffectLibName` | (null) | — |
| `SCItemSuitHelmetParams.hasFirstPersonGeometry` | — | true |
| `SCLinearMovementParams.LinearAccelerationDecay` | 10.0 | — |
| `SCMaxLinearVelocityParams.MaxLinearVelocity` | 0.85, 1.5, 3.0 | — |
| `SCMaxLinearVelocityParams.MaxLinearVelocityWithBoost` | 1.0, 2.0, 4.0 | — |
| `SCharacterArchetypeAdditiveAssetList.debugName` | — | Hair, Hair Colors |
| `SCommentEntityParams.fixed` | — | true |
| `SDissolveSelfGameplayTrigger.dissolveRange` | — | OnlySelf |
| `SEntityDummyPhysicsControllerParams.Mass` | 1.0 | — |
| `SEntityEffectSystem_SmoothnessModifier.smoothnessSpeed` | — | 15.0 |
| `SEntityStaticPhysicsControllerParams.Mass` | — | 1022.0, 2044.0, 26569.0, 32700.0, 4088.0, 8175.0 |
| `SGasMass.Mass` | 0.00625 | 0.003125 |
| `SGeometryDataParams.BBoxRadius` | — | 20000.0 |
| `SGeometryDataParams.Interference` | — | 0.3 |
| `SGeometryDataParams.LodRatio` | 25 | — |
| `SInteractionPointParams.InteractionPromptLabelVerticalOffset` | — | 0.0 |
| `SInteractionPointParams.Tags` | null | — |
| `SItemDefinition.ignoredAttachAxis` | — | Default |
| `SItemPortContainerComponentParams.RequiredItemTags` | — | Keycard_Faction_A_HighSec, Keycard_Faction_A_LowSec, Keycard_Faction_A_MedSec, Pillow |
| `SItemPortDef.InteractionBaseSize` | — | 1.0, 1.6 |
| `SItemPortDefHelper.ItemOffsetHelperName` | — | HelmetHipAttachBack |
| `SLightGroupComponentParams.attachViaObjectLink` | — | true |
| `SLightItem.glowLinkTarget` | — | mesh_antenna_light, mesh_light_1, mesh_light_antenna, mesh_light_arm_top, mesh_light_wing_left, mesh_light_wing_left_end, mesh_light_wing_right, mesh_light_wing_right_end |
| `SLightStatePreset.delayWhileBlack` | — | 0.0, 0.5 |
| `SLightStatePreset.fadeFromBlack` | — | false |
| `SLightStatePreset.tag` | — | delay_slow, off, off_mast, on_mast, quick, quick_delay, slow |
| `SLightStatePreset.transitionLength` | — | 0.2, 0.25, 0.3, 0.5, 1.0, 1.5 |
| `SLoadoutRequirementTags.RequiredTags` | — | null |
| `SMastergraphStateOverride.subsumptionActivityName` | Sandworm_Combat, Sandworm_Peaceful, SimpleCreature_Combat | — |
| `SOnInteractionStateChangeTriggers.gameplayTriggers` | — | null |
| `SReputationStandingMapParams.reputationCeiling` | 1282000, 95251 | 18461, 238000 |
| `SSalvageRepairCardParams.cardLerpSpeed` | 6.5 | 13.0 |
| `SSequencerSpawnInItemportSpawnerTaskParams.triggerAreas` | true | — |
| `SShieldAbsorption.Max` | 0.45 | 0.8 |
| `SShieldResistance.Max` | 0.25 | 0.45, 0.5 |
| `SShieldResistance.Min` | — | 0.35, 0.4 |
| `SSimulationParamsPendulumHalfCone.ConeAngle` | — | 45.0 |
| `SSimulationParamsPendulumHalfCone.Damping` | — | 1.0, 2.0 |
| `SSimulationParamsPendulumHalfCone.Gravity` | — | 9.81 |
| `SSimulationParamsPendulumHalfCone.JointSpring` | — | 0.0 |
| `SSimulationParamsPendulumHalfCone.Mass` | — | 1.0, 5.0 |
| `SSimulationParamsPendulumHingePlane.HingeRotation` | 90.0 | — |
| `SSimulationParamsPendulumHingePlane.SimFPS` | 10 | — |
| `SSpawnOnlyOnRequest.maxEntities` | 1 | — |
| `SSphereHazardAreaShapeParams.radius` | — | 500.0 |
| `SStateCheck.stateName` | Completed | — |
| `SStateCheck.stateTypeName` | CodeState | — |
| `SSubstractHealthRatio.healthRatio` | — | 0.35 |
| `STargetableItemType.type` | — | Creature_Large |
| `STractorBeamHoloVisualParams.minAlignmentValidHolo` | 0.85 | 0.8 |
| `SWeaponAIDataParams.bulletBendingAngleLimit` | — | 0.0, 2.0 |
| `SWeaponAIDataParams.idealCombatRange` | — | 10.0, 15.0, 150.0, 20.0, 25.0 |
| `SWeaponAIDataParams.maxFiringRange` | — | 100.0, 1500.0, 200.0, 25.0, 40.0, 60.0 |
| `SWeaponActionFireBeamParams.hitRadius` | — | 500.0 |
| `SWeaponActionFireBurstParams.fireRate` | — | 60 |
| `SWeaponConnectionParams.heatReduceWhenOverheatIsFixed` | — | 300000.0 |
| `SWeaponProceduralAimRecoilCurveConfigDef.minDecayTime` | — | 0.8 |
| `SWeaponProceduralAimRecoilCurveConfigDef.recoilSmoothTime` | — | 0.033 |
| `SWeaponProceduralBodyRecoilConfigDef.hipsDampStrength` | — | 9.0 |
| `SWeaponProceduralBodyRecoilConfigDef.hipsDampStrengthEnd` | — | 10.0 |
| `SWeaponProceduralBodyRecoilConfigDef.spineDampStrength` | — | 14.0 |
| `SWeaponProceduralBodyRecoilConfigDef.spineDampStrengthEnd` | — | 14.0 |
| `SWeaponProceduralBodyRecoilConfigDef.spinePushForce` | — | 0.08 |
| `SWeaponProceduralBodyRecoilConfigDef.spinePushForceFirst` | — | 0.15 |
| `SWeaponProceduralHandsRecoilCurveConfigDef.minDecayTime` | — | 0.7 |
| `SWeaponProceduralHeadRecoilCurveConfigDef.frequency` | — | 12.0 |
| `SWeaponProceduralHeadRecoilCurveConfigDef.smoothingSpeed` | — | 12.0 |
| `SWeaponSimplifiedHeatParams.overheatTemperature` | — | 100000000.0 |
| `SXYZCurvesWithMaxValues.xMaxValue` | range -0.0025..9.0 | range -0.0025..13.0 |
| `SetDensityClassGameplayTrigger.densityClass` | null | — |
| `SpawnerRequestGameplayTrigger.entityToSpawn` | — | null |
| `SpawnerRequestGameplayTrigger.triggerAreas` | — | true |
| `StarMapObject.overrideShowInRouteOnly` | — | True |
| `SubHarvestableConfig.initialSlotsProbability` | range 0.005..1.0 | range 0.0..1.0 |
| `SurfaceRaindrops_Override.enabled` | true | — |
| `TQSWeightInputFloatValue.condition` | — | timeSinceTargeted_from_puppet |
| `TQSWeightInputFloatValue.value` | — | 20.0 |
| `TagsDNFTerm.positiveTags` | — | null |
| `TargetGameplayTrigger.gameplayTriggers` | null | — |
| `TimeValue_Partitioned.seconds` | — | 60.0 |
| `TrailFadingSettings.minimumVisibleSpeed` | 10.0 | 8.0 |
| `TrailFadingSettings.speedFadeRatio` | 0.3 | 0.2 |
| `TypeSubtypeParams.itemType` | — | Char_Clothing_Liner |
| `UIRenderToTextureEntityComponentParams.interactionDistance` | — | 8.0 |
| `UISimpleRenderNodeEntityComponentParams.minimumBounds` | — | 0.1 |
| `UndergroundCreatureHelpersComponent.overrideExitDecayTimeToStart` | — | 600.0 |
| `UndergroundCreatureHelpersComponent.startExitDecayingImmediately` | — | true |
| `VariableDeclaration_LocationEntities.subsumptionVariableName` | — | DropshipLandingPoint_O, Equipment_BP, ExisitingItemsToDestroy_O, MissingPersonSpawnHelper_BP, O_SpawnClosetManager, SelectedAZs_O, ServerRack_BP, Spawn_Tagpoint_O |
| `VehicleComponentParams.crewSize` | — | 65 |
| `VehicleComponentParams.fusePenetrationDamageMultiplier` | 2.727273 | 0.3 |
| `VehicleComponentParams.typesToHitWithExplosions` | — | AttachedPart, GroundVehicleMissileLauncher |
| `WakeMFXEntityParams.sizeScaleMultiplier` | — | 1.0 |
| `WeatherEffects_Atmosphere_PropertyValue.propertyType` | Humidity | — |

## Related

- [DataCore record map](README.md): both builds' record, folder and struct counts, and which folders the datasets read
- [fire](fire.md#live-vs-ptu): fire rules identical; PTU adds missile templates with igniters
- [item-resource-network](item-resource-network.md#live-vs-ptu): power distribution 0.5 → 0.2, shield generation, fuel resource rename
- [damage-health](damage-health.md#live-vs-ptu): shield, armour and turret rebalance, explosion radii to 2,000 m
- [ordnance-sensors](ordnance-sensors.md#live-vs-ptu): 13 new missile records, radar contact types, bomb racks
- [quantum-flight](quantum-flight.md#live-vs-ptu): EVA thrust, star map presets and route flags, flight controller changes
- [rooms-atmosphere](rooms-atmosphere.md#live-vs-ptu): suit oxygen, helmets, connectors, hazard areas, Nyx templates
- [The data pack](../datasets/README.md): published PTU tags built from 5.0.202.46035
- [changelog 2026-11-27](../changelog.md#2026-11-27): the DataCore pass this diff belongs to
