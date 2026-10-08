
/* WARNING: Removing unreachable block (ram,0x009a2aa0) */
/* WARNING: Removing unreachable block (ram,0x009a2a60) */
/* WARNING: Removing unreachable block (ram,0x009a2c54) */
/* WARNING: Removing unreachable block (ram,0x009a2c14) */
/* WARNING: Removing unreachable block (ram,0x009a2bd4) */
/* WARNING: Removing unreachable block (ram,0x009a2b94) */
/* WARNING: Removing unreachable block (ram,0x009a2a20) */
/* WARNING: Removing unreachable block (ram,0x009a29e0) */
/* WARNING: Removing unreachable block (ram,0x009a29a0) */
/* WARNING: Removing unreachable block (ram,0x009a2960) */
/* WARNING: Removing unreachable block (ram,0x009a2920) */
/* WARNING: Removing unreachable block (ram,0x009a28e0) */
/* WARNING: Removing unreachable block (ram,0x009a28a0) */
/* WARNING: Removing unreachable block (ram,0x009a2860) */
/* WARNING: Removing unreachable block (ram,0x009a2880) */
/* WARNING: Removing unreachable block (ram,0x009a28c0) */
/* WARNING: Removing unreachable block (ram,0x009a2900) */
/* WARNING: Removing unreachable block (ram,0x009a2940) */
/* WARNING: Removing unreachable block (ram,0x009a2980) */
/* WARNING: Removing unreachable block (ram,0x009a29c0) */
/* WARNING: Removing unreachable block (ram,0x009a2a00) */
/* WARNING: Removing unreachable block (ram,0x009a2a40) */
/* WARNING: Removing unreachable block (ram,0x009a2bb4) */
/* WARNING: Removing unreachable block (ram,0x009a2bf4) */
/* WARNING: Removing unreachable block (ram,0x009a2c34) */
/* WARNING: Removing unreachable block (ram,0x009a2c74) */
/* WARNING: Removing unreachable block (ram,0x009a2a80) */
/* WARNING: Removing unreachable block (ram,0x009a2ac0) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WARNING: Unknown calling convention -- yet parameter storage is locked */
/* InitConnection() */

void InitConnection(void)

{
  VariantDB *this;
  char cVar1;
  bool bVar2;
  int iVar3;
  undefined4 uVar4;
  Entity *pEVar5;
  GameLogicComponent *this_00;
  undefined8 uVar6;
  HTTPComponent *this_01;
  long lVar7;
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  *psVar8;
  App *this_02;
  long lVar9;
  long *plVar10;
  MessageManager *pMVar11;
  undefined8 *puVar12;
  Entity *pEVar13;
  int *piVar14;
  char *pcVar15;
  float fVar16;
  undefined8 uVar17;
  undefined8 uVar18;
  code *local_9d0;
  slot<boost::function<void(VariantList*)>> asStack_9c8 [8];
  long *local_9c0;
  ulong local_9b8;
  undefined1 auStack_9b0 [24];
  undefined1 auStack_998 [8];
  long local_990;
  undefined1 auStack_988 [8];
  long local_980;
  undefined1 auStack_978 [8];
  long local_970;
  float local_968;
  undefined4 local_964;
  undefined1 auStack_960 [8];
  long local_958;
  code *local_950;
  slot<boost::function<void(VariantList*)>> asStack_948 [8];
  long *local_940;
  ulong local_938;
  undefined1 auStack_930 [24];
  undefined1 auStack_918 [8];
  long local_910;
  code *local_908;
  slot<boost::function<void(VariantList*)>> asStack_900 [8];
  long *local_8f8;
  ulong local_8f0;
  undefined1 auStack_8e8 [24];
  undefined1 auStack_8d0 [8];
  long local_8c8;
  code *local_8c0;
  slot<boost::function<void(VariantList*)>> asStack_8b8 [8];
  long *local_8b0;
  ulong local_8a8;
  undefined1 auStack_8a0 [24];
  undefined1 auStack_888 [8];
  long local_880;
  undefined1 auStack_878 [8];
  long local_870;
  undefined1 auStack_868 [8];
  long local_860;
  undefined1 auStack_858 [8];
  long local_850;
  long local_848;
  uint local_840 [2];
  undefined1 *local_838;
  undefined1 auStack_830 [8];
  long local_828;
  long local_820;
  undefined1 auStack_818 [8];
  long local_810;
  undefined1 auStack_808 [8];
  long local_800;
  long local_7f8;
  undefined1 auStack_7f0 [8];
  long local_7e8;
  undefined1 auStack_7e0 [8];
  long local_7d8;
  long local_7d0;
  undefined1 auStack_7c8 [8];
  long local_7c0;
  undefined1 auStack_7b8 [8];
  undefined1 auStack_7b0 [8];
  long local_7a8;
  undefined1 auStack_7a0 [8];
  long local_798;
  undefined1 auStack_790 [8];
  long local_788;
  undefined1 auStack_780 [8];
  long local_778 [2];
  connection acStack_768 [24];
  connection acStack_750 [24];
  connection acStack_738 [24];
  connection acStack_720 [24];
  undefined4 local_708 [8];
  undefined1 *local_6e8;
  undefined8 local_6e0;
  undefined4 local_6d8 [2];
  long local_6d0;
  undefined1 *local_6b8;
  undefined8 local_6b0;
  VariantList aVStack_6a8 [48];
  Variant aVStack_678 [32];
  undefined1 auStack_658 [16];
  Variant aVStack_648 [48];
  Variant aVStack_618 [48];
  Variant aVStack_5e8 [48];
  Variant aVStack_5b8 [48];
  undefined4 local_588 [8];
  undefined1 *local_568;
  undefined8 local_560;
  undefined4 local_558 [4];
  uint local_548;
  undefined1 *local_538;
  signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
  *local_530;
  undefined4 local_528 [8];
  undefined1 *local_508;
  undefined8 local_500;
  undefined4 local_4f8 [8];
  undefined1 *local_4d8;
  undefined8 local_4d0;
  undefined4 local_4c8 [8];
  undefined1 *local_4a8;
  undefined8 local_4a0;
  undefined4 local_498 [8];
  undefined1 *local_478;
  undefined8 local_470;
  undefined4 local_468 [8];
  undefined1 *local_448;
  undefined8 local_440;
  undefined4 local_438 [8];
  undefined1 *local_418;
  undefined8 local_410;
  undefined4 local_408 [8];
  undefined1 *local_3e8;
  undefined8 local_3e0;
  undefined4 local_3d8 [8];
  undefined1 *local_3b8;
  undefined8 local_3b0;
  undefined4 local_3a8 [8];
  undefined1 *local_388;
  undefined8 local_380;
  undefined4 local_378 [8];
  undefined1 *local_358;
  undefined8 local_350;
  undefined **local_348;
  undefined **local_340 [7];
  undefined1 auStack_308 [16];
  long local_2f8;
  undefined **appuStack_2f0 [33];
  undefined **local_1e8;
  undefined **local_1e0 [7];
  undefined1 auStack_1a8 [16];
  long local_198;
  undefined **appuStack_190 [33];
  long local_88;

  local_88 = ___stack_chk_guard;
  KillWorldSelectMenu();
                    /* catch() { ... } // from try @ 009a1990 with catch @ 009a18c8
                       catch() { ... } // from try @ 009a1c10 with catch @ 009a18c8 */
  InitLog();
  if (g_bTryAltPath == '\0') {
    pcVar15 = "Getting `wserver address``...";
  }
  else {
    pcVar15 = "Getting `wserver address`` (using alternate) ...";
  }
  LogToConsole(pcVar15);
  pEVar5 = (Entity *)GetEntityRoot();
  FUN_010edbf8(local_778,"InitConnection",auStack_780);
  Entity::RemoveEntityByNameSafe(pEVar5,(string *)local_778,true);
  if ((undefined8 *)(local_778[0] + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_778[0] + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* try { // try from 009a286c to 00aa2873 has its CatchHandler @ 009a2974 */
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_778[0] + -0x18));
    }
  }
  this_00 = (GameLogicComponent *)GetGameLogic();
  GameLogicComponent::KillWorld(this_00,true);
  pEVar5 = (Entity *)GetEntityRoot();
                    /* try { // try from 009a195c to 00aa198f has its CatchHandler @ 009a1e2c */
  FUN_010edbf8(&local_788,"GUI",auStack_790);
  uVar6 = Entity::GetEntityByName(pEVar5,(string *)&local_788);
  FUN_010edbf8(&local_798,"InitConnection",auStack_7a0);
                    /* try { // try from 009a1990 to 00aa1a07 has its CatchHandler @ 009a18c8 */
  FUN_010edbf8(&local_7a8,"interface/large/generic_menu.rttex",auStack_7b0);
  pEVar5 = (Entity *)CreateOverlayEntity(0,0,uVar6,&local_798,&local_7a8);
  if ((undefined8 *)(local_7a8 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_7a8 + -8);
    do {
                    /* catch() { ... } // from try @ 009a25d8 with catch @ 009a2558 */
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
                    /* try { // try from 009a288c to 00aa28a3 has its CatchHandler @ 009a29bc */
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_7a8 + -0x18));
    }
  }
  if ((undefined8 *)(local_798 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_798 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_798 + -0x18));
    }
  }
  if ((undefined8 *)(local_788 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_788 + -8);
    do {
      iVar3 = *piVar14;
                    /* try { // try from 009a25a8 to 00aa25d7 has its CatchHandler @ 009a26f4 */
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
                    /* try { // try from 009a28d4 to 00aa2a3f has its CatchHandler @ 009a27fc */
      operator_delete((undefined8 *)(local_788 + -0x18));
    }
  }
  GetScreenSize();
  EntitySetScaleBySize(pEVar5,auStack_7b8,0,0);
  this_01 = operator_new(0x188);
                    /* try { // try from 009a1a08 to 00aa1a33 has its CatchHandler @ 009a1e20 */
  HTTPComponent::HTTPComponent(this_01);
  lVar7 = Entity::AddComponent(pEVar5,(EntityComponent *)this_01);
  local_448 = &DAT_016128e8;
  local_468[0] = 0;
  local_440 = 0;
                    /* try { // try from 009a1a34 to 00aa1a47 has its CatchHandler @ 009a1e6c */
  local_438[0] = 0;
  local_410 = 0;
  local_408[0] = 0;
  local_3e0 = 0;
  local_3d8[0] = 0;
  local_3b0 = 0;
                    /* try { // try from 009a1a58 to 00aa1a63 has its CatchHandler @ 009a1e64 */
  local_3a8[0] = 0;
  local_380 = 0;
                    /* try { // try from 009a1a64 to 00aa1a77 has its CatchHandler @ 009a1ea4 */
  local_378[0] = 0;
  local_350 = 0;
                    /* try { // try from 009a1a78 to 00aa1a8b has its CatchHandler @ 009a1edc */
  local_418 = local_448;
  local_3e8 = local_448;
  local_3b8 = local_448;
  local_388 = local_448;
  local_358 = local_448;
  FUN_010edbf8(&local_7c0,"version",auStack_7c8);
  Variant::Set((string *)local_468);
                    /* try { // try from 009a1a8c to 00aa1a9b has its CatchHandler @ 009a1ee4 */
  if ((undefined8 *)(local_7c0 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_7c0 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_7c0 + -0x18));
    }
  }
  GetApp();
  fVar16 = (float)App::GetVersion();
  toString<float>(fVar16);
                    /* try { // try from 009a1abc to 00aa1ac7 has its CatchHandler @ 009a1e64 */
  Variant::Set((string *)local_438);
  if ((undefined8 *)(local_7d0 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 009a25d8 to 00aa27fb has its CatchHandler @ 009a2558 */
    piVar14 = (int *)(local_7d0 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_7d0 + -0x18));
    }
  }
                    /* try { // try from 009a1adc to 00aa1b3b has its CatchHandler @ 009a1e20 */
  FUN_010edbf8(&local_7d8,"AddPostData",auStack_7e0);
  this = (VariantDB *)(lVar7 + 0x30);
  psVar8 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
            *)VariantDB::GetFunction(this,(string *)&local_7d8);
  boost::
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  ::operator()(psVar8,(VariantList *)local_468);
  if ((undefined8 *)(local_7d8 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_7d8 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_7d8 + -0x18));
    }
  }
  FUN_010edbf8(&local_7e8,"platform",auStack_7f0);
  Variant::Set((string *)local_468);
  if ((undefined8 *)(local_7e8 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_7e8 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_7e8 + -0x18));
    }
  }
                    /* try { // try from 009a1b3c to 00aa1b47 has its CatchHandler @ 009a1f68 */
  uVar4 = GetEmulatedPlatformID();
                    /* try { // try from 009a1b48 to 00aa1b5b has its CatchHandler @ 009a1f70 */
  FUN_010d5604(&local_348,0x10);
  FUN_010cf86c(&local_348,uVar4);
  FUN_010d4544(&local_7f8,local_340);
                    /* try { // try from 009a1b80 to 00aa1c0f has its CatchHandler @ 009a1e20 */
  appuStack_2f0[0] = &PTR_FUN_01479310;
  local_340[0] = &PTR_FUN_014a4540;
  local_348 = &PTR_FUN_014792e8;
  if ((undefined8 *)(local_2f8 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_2f8 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
                    /* catch() { ... } // from try @ 009a286c with catch @ 009a2974 */
      operator_delete((undefined8 *)(local_2f8 + -0x18));
    }
  }
  local_340[0] = &PTR_FUN_01479760;
  FUN_010cac34(auStack_308);
  FUN_010b0588(appuStack_2f0);
  Variant::Set((string *)local_438);
  if ((undefined8 *)(local_7f8 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_7f8 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_7f8 + -0x18));
    }
  }
  FUN_010edbf8(&local_800,"AddPostData",auStack_808);
  psVar8 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
            *)VariantDB::GetFunction(this,(string *)&local_800);
  boost::
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  ::operator()(psVar8,(VariantList *)local_468);
                    /* try { // try from 009a1c10 to 00aa20d7 has its CatchHandler @ 009a18c8 */
  if ((undefined8 *)(local_800 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_800 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_800 + -0x18));
                    /* catch() { ... } // from try @ 009a288c with catch @ 009a29bc */
    }
  }
  FUN_010edbf8(&local_810,"protocol",auStack_818);
  Variant::Set((string *)local_468);
  if ((undefined8 *)(local_810 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_810 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_810 + -0x18));
    }
  }
  FUN_010d5604(&local_1e8,0x10);
  FUN_010cf86c(&local_1e8,0x3f);
  FUN_010d4544(&local_820,local_1e0);
  local_1e0[0] = &PTR_FUN_014a4540;
  appuStack_190[0] = &PTR_FUN_01479310;
  local_1e8 = &PTR_FUN_014792e8;
  if ((undefined8 *)(local_198 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_198 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_198 + -0x18));
    }
  }
  local_1e0[0] = &PTR_FUN_01479760;
  FUN_010cac34(auStack_1a8);
  FUN_010b0588(appuStack_190);
  Variant::Set((string *)local_438);
  if ((undefined8 *)(local_820 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_820 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_820 + -0x18));
    }
  }
  FUN_010edbf8(&local_828,"AddPostData",auStack_830);
  psVar8 = (signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
            *)VariantDB::GetFunction(this,(string *)&local_828);
  boost::
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  ::operator()(psVar8,(VariantList *)local_468);
  if ((undefined8 *)(local_828 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_828 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_828 + -0x18));
    }
  }
  local_838 = &DAT_016128e8;
  local_588[0] = 0;
  local_560 = 0;
  local_558[0] = 0;
  local_530 = (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
               *)0x0;
  local_528[0] = 0;
  local_500 = 0;
  local_4f8[0] = 0;
  local_4d0 = 0;
  local_4c8[0] = 0;
  local_4a0 = 0;
  local_498[0] = 0;
  local_470 = 0;
  local_568 = local_838;
  local_538 = local_838;
  local_508 = local_838;
  local_4d8 = local_838;
  local_4a8 = local_838;
  local_478 = local_838;
  this_02 = (App *)GetApp();
  App::GetServerInfo(this_02,(string *)&local_838,local_840);
  if (g_bTryAltPath != '\0') {
    FUN_010f01cc(&local_838,"growtopia2.com",0xe);
  }
  lVar9 = GetApp();
  FUN_010f1568(&local_848,lVar9 + 0xf98);
  plVar10 = (long *)(local_848 + -0x18);
  lVar9 = *plVar10;
  if (plVar10 != &DAT_016128d0) {
    piVar14 = (int *)(local_848 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete(plVar10);
    }
  }
  if (lVar9 == 0) {
                    /* catch() { ... } // from try @ 009a1a8c with catch @ 009a1ee4 */
    Variant::Set((string *)local_588);
    local_558[0] = 5;
    local_548 = local_840[0];
    if (local_530 !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(local_530,(Variant *)local_558);
    }
    FUN_010edbf8(&local_870,"growtopia/server_data.php",auStack_878);
    Variant::Set((string *)local_528);
    if ((undefined8 *)(local_870 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 009a2ae4 to 00aa2aef has its CatchHandler @ 009a2bf4 */
      piVar14 = (int *)(local_870 + -8);
      do {
                    /* try { // try from 009a2af0 to 00aa2c53 has its CatchHandler @ 009a2a40 */
        iVar3 = *piVar14;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar2) {
          *piVar14 = iVar3 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 < 1) {
        operator_delete((undefined8 *)(local_870 + -0x18));
      }
    }
    FUN_010edbf8(&local_880,"OnError",auStack_888);
    uVar6 = VariantDB::GetFunction(this,(string *)&local_880);
                    /* catch() { ... } // from try @ 009a1b3c with catch @ 009a1f68 */
                    /* catch() { ... } // from try @ 009a1b48 with catch @ 009a1f70 */
    local_8c0 = ServerInfoOnError;
    boost::slot<boost::function<void(VariantList*)>>::slot<void(*)(VariantList*)>
              (asStack_8b8,(_func_void_VariantList_ptr *)&local_8c0);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::connect(acStack_720,uVar6,asStack_8b8,0);
    boost::signals::connection::~connection(acStack_720);
    if (local_8a8 != 0) {
      if (((local_8a8 & 1) == 0) && (*(code **)(local_8a8 & 0xfffffffffffffffe) != (code *)0x0)) {
        (**(code **)(local_8a8 & 0xfffffffffffffffe))(auStack_8a0,auStack_8a0,2);
      }
      local_8a8 = 0;
    }
    if (local_8b0 != (long *)0x0) {
      plVar10 = local_8b0 + 1;
      do {
        iVar3 = (int)*plVar10 + -1;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(plVar10,0x10);
        if (bVar2) {
          *(int *)plVar10 = iVar3;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 == 0) {
        (**(code **)(*local_8b0 + 0x10))(local_8b0);
        piVar14 = (int *)((long)local_8b0 + 0xc);
        do {
          iVar3 = *piVar14;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
          if (bVar2) {
            *piVar14 = iVar3 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar3 + -1 == 0) {
          (**(code **)(*local_8b0 + 0x18))(local_8b0);
        }
      }
    }
    if ((undefined8 *)(local_880 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_880 + -8);
      do {
        iVar3 = *piVar14;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar2) {
          *piVar14 = iVar3 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 < 1) {
        operator_delete((undefined8 *)(local_880 + -0x18));
      }
    }
    FUN_010edbf8(&local_8c8,"OnFinish",auStack_8d0);
    uVar6 = VariantDB::GetFunction(this,(string *)&local_8c8);
    local_908 = ServerInfoHTTPFinish;
    boost::slot<boost::function<void(VariantList*)>>::slot<void(*)(VariantList*)>
              (asStack_900,(_func_void_VariantList_ptr *)&local_908);
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::connect(acStack_738,uVar6,asStack_900,0);
    boost::signals::connection::~connection(acStack_738);
    if (local_8f0 != 0) {
      if (((local_8f0 & 1) == 0) && (*(code **)(local_8f0 & 0xfffffffffffffffe) != (code *)0x0)) {
        (**(code **)(local_8f0 & 0xfffffffffffffffe))(auStack_8e8,auStack_8e8,2);
      }
      local_8f0 = 0;
    }
    if (local_8f8 != (long *)0x0) {
      plVar10 = local_8f8 + 1;
      do {
        iVar3 = (int)*plVar10 + -1;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(plVar10,0x10);
        if (bVar2) {
          *(int *)plVar10 = iVar3;
          cVar1 = ExclusiveMonitorsStatus();
        }
                    /* try { // try from 009a20d8 to 00aa213b has its CatchHandler @ 009a20d8
                       catch() { ... } // from try @ 009a20d8 with catch @ 009a20d8
                       catch() { ... } // from try @ 009a21e0 with catch @ 009a20d8 */
      } while (cVar1 != '\0');
      if (iVar3 == 0) {
        (**(code **)(*local_8f8 + 0x10))(local_8f8);
        piVar14 = (int *)((long)local_8f8 + 0xc);
        do {
          iVar3 = *piVar14;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
          if (bVar2) {
            *piVar14 = iVar3 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar3 + -1 == 0) {
          (**(code **)(*local_8f8 + 0x18))(local_8f8);
        }
      }
    }
    if ((undefined8 *)(local_8c8 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_8c8 + -8);
      do {
        iVar3 = *piVar14;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar2) {
          *piVar14 = iVar3 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
                    /* catch() { ... } // from try @ 009a2a94 with catch @ 009a2b44 */
      } while (cVar1 != '\0');
      if (iVar3 < 1) {
        operator_delete((undefined8 *)(local_8c8 + -0x18));
      }
    }
    FUN_010edbf8(&local_910,"OnStatusUpdate",auStack_918);
                    /* try { // try from 009a213c to 00aa215f has its CatchHandler @ 009a2398 */
    uVar6 = VariantDB::GetFunction(this,(string *)&local_910);
    local_950 = ServerInfoStatusUpdate;
                    /* try { // try from 009a2160 to 00aa216b has its CatchHandler @ 009a23a0 */
    boost::slot<boost::function<void(VariantList*)>>::slot<void(*)(VariantList*)>
              (asStack_948,(_func_void_VariantList_ptr *)&local_950);
                    /* try { // try from 009a2174 to 00aa217b has its CatchHandler @ 009a23a8 */
    boost::
    signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
    ::connect(acStack_750,uVar6,asStack_948,0);
    boost::signals::connection::~connection(acStack_750);
    if (local_938 != 0) {
      if (((local_938 & 1) == 0) && (*(code **)(local_938 & 0xfffffffffffffffe) != (code *)0x0)) {
                    /* try { // try from 009a219c to 00aa21df has its CatchHandler @ 009a2398 */
        (**(code **)(local_938 & 0xfffffffffffffffe))(auStack_930,auStack_930,2);
      }
      local_938 = 0;
    }
    if (local_940 != (long *)0x0) {
      plVar10 = local_940 + 1;
      do {
        iVar3 = (int)*plVar10 + -1;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(plVar10,0x10);
        if (bVar2) {
          *(int *)plVar10 = iVar3;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 == 0) {
        (**(code **)(*local_940 + 0x10))(local_940);
                    /* try { // try from 009a21e0 to 00aa2557 has its CatchHandler @ 009a20d8 */
        piVar14 = (int *)((long)local_940 + 0xc);
        do {
          iVar3 = *piVar14;
          cVar1 = '\x01';
          bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
          if (bVar2) {
            *piVar14 = iVar3 + -1;
            cVar1 = ExclusiveMonitorsStatus();
          }
        } while (cVar1 != '\0');
        if (iVar3 + -1 == 0) {
          (**(code **)(*local_940 + 0x18))(local_940);
        }
      }
    }
    if ((undefined8 *)(local_910 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_910 + -8);
      do {
        iVar3 = *piVar14;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar2) {
          *piVar14 = iVar3 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 < 1) {
        operator_delete((undefined8 *)(local_910 + -0x18));
      }
    }
    pMVar11 = (MessageManager *)GetMessageManager();
    FUN_010edbf8(&local_958,&DAT_01118166,auStack_960);
    uVar4 = GetTiming();
    MessageManager::CallComponentFunction(pMVar11,lVar7,1000,&local_958,local_588,uVar4);
    if ((undefined8 *)(local_958 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_958 + -8);
      do {
        iVar3 = *piVar14;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar2) {
          *piVar14 = iVar3 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 < 1) {
        operator_delete((undefined8 *)(local_958 + -0x18));
      }
    }
  }
  else {
    local_6b0 = 0;
    local_6d8[0] = 7;
    local_6d0 = lVar7;
    local_6b8 = &DAT_016128e8;
    FUN_010edbf8(&local_850,"server|localhost\nport|16999\ntype|1\n",auStack_858);
    local_708[0] = 0;
    local_6e0 = 0;
    local_6e8 = &DAT_016128e8;
    Variant::Set((string *)local_708);
    VariantList::VariantList(aVStack_6a8,local_6d8,local_708);
    Variant::~Variant((Variant *)local_708);
                    /* catch() { ... } // from try @ 009a1a08 with catch @ 009a1e20
                       catch() { ... } // from try @ 009a1adc with catch @ 009a1e20
                       catch() { ... } // from try @ 009a1b80 with catch @ 009a1e20 */
    if ((undefined8 *)(local_850 + -0x18) != &DAT_016128d0) {
                    /* catch() { ... } // from try @ 009a28d4 with catch @ 009a27fc */
      piVar14 = (int *)(local_850 + -8);
      do {
        iVar3 = *piVar14;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar2) {
          *piVar14 = iVar3 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 < 1) {
        operator_delete((undefined8 *)(local_850 + -0x18));
      }
    }
    Variant::~Variant((Variant *)local_6d8);
                    /* catch() { ... } // from try @ 009a195c with catch @ 009a1e2c */
    pMVar11 = (MessageManager *)GetMessageManager();
    uVar4 = GetTiming();
    MessageManager::CallStaticFunction(pMVar11,ServerInfoHTTPFinish,10,aVStack_6a8,uVar4);
                    /* catch() { ... } // from try @ 009a1a58 with catch @ 009a1e64
                       catch() { ... } // from try @ 009a1abc with catch @ 009a1e64 */
    FUN_010edbf8(&local_860,"server override detected, faking .php load to",auStack_868);
                    /* catch() { ... } // from try @ 009a1a34 with catch @ 009a1e6c */
    puVar12 = (undefined8 *)FUN_010ee654(&local_860,auStack_658);
    pcVar15 = (char *)*puVar12;
    *puVar12 = &DAT_016128e8;
    LogToConsole(pcVar15);
    if (pcVar15 + -0x18 != (char *)&DAT_016128d0) {
      piVar14 = (int *)(pcVar15 + -8);
      do {
        iVar3 = *piVar14;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar2) {
          *piVar14 = iVar3 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 < 1) {
        operator_delete(pcVar15 + -0x18);
      }
    }
                    /* catch() { ... } // from try @ 009a1a64 with catch @ 009a1ea4 */
    if ((undefined8 *)(local_860 + -0x18) != &DAT_016128d0) {
      piVar14 = (int *)(local_860 + -8);
      do {
        iVar3 = *piVar14;
                    /* try { // try from 009a2854 to 00aa285f has its CatchHandler @ 009a2928 */
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar2) {
          *piVar14 = iVar3 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 < 1) {
        operator_delete((undefined8 *)(local_860 + -0x18));
      }
    }
    Variant::~Variant(aVStack_5b8);
    Variant::~Variant(aVStack_5e8);
    Variant::~Variant(aVStack_618);
    Variant::~Variant(aVStack_648);
    Variant::~Variant(aVStack_678);
                    /* catch() { ... } // from try @ 009a1a78 with catch @ 009a1edc */
    Variant::~Variant((Variant *)aVStack_6a8);
  }
  local_968 = 1.0;
  local_964 = 1;
  uVar6 = iPadMapY(20.0);
  GetFontAndScaleToFitThisLinesPerScreenY((eFont *)&local_964,&local_968,9.0);
  FUN_010edbf8(&local_970,"Cancel",auStack_978);
  uVar17 = iPadMapX(100.0);
  uVar18 = iPadMapY(630.0);
  FUN_010edbf8(&local_980,"Cancel",auStack_988);
  pEVar13 = (Entity *)CreateTextButtonEntity(uVar17,uVar18,pEVar5,&local_970,&local_980,0);
  if ((undefined8 *)(local_980 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_980 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete((undefined8 *)(local_980 + -0x18));
    }
  }
  if ((undefined8 *)(local_970 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_970 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
                    /* try { // try from 009a2a94 to 00aa2a9f has its CatchHandler @ 009a2b44 */
      operator_delete((undefined8 *)(local_970 + -0x18));
    }
  }
  FUN_010edbf8(&local_990,"OnButtonSelected",auStack_998);
  uVar17 = VariantDB::GetFunction((VariantDB *)(pEVar13 + 0x70),(string *)&local_990);
  local_9d0 = ConnectMenuOnSelect;
  boost::slot<boost::function<void(VariantList*)>>::slot<void(*)(VariantList*)>
            (asStack_9c8,(_func_void_VariantList_ptr *)&local_9d0);
  boost::
  signal1<void,VariantList*,boost::last_value<void>,int,std::less<int>,boost::function<void(VariantList*)>>
  ::connect(acStack_768,uVar17,asStack_9c8,0);
  boost::signals::connection::~connection(acStack_768);
  if (local_9b8 != 0) {
    if (((local_9b8 & 1) == 0) && (*(code **)(local_9b8 & 0xfffffffffffffffe) != (code *)0x0)) {
      (**(code **)(local_9b8 & 0xfffffffffffffffe))(auStack_9b0,auStack_9b0,2);
    }
                    /* catch() { ... } // from try @ 009a213c with catch @ 009a2398
                       catch() { ... } // from try @ 009a219c with catch @ 009a2398 */
    local_9b8 = 0;
  }
                    /* catch() { ... } // from try @ 009a2160 with catch @ 009a23a0 */
  if (local_9c0 != (long *)0x0) {
    plVar10 = local_9c0 + 1;
    do {
                    /* catch() { ... } // from try @ 009a2174 with catch @ 009a23a8 */
      iVar3 = (int)*plVar10 + -1;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(plVar10,0x10);
      if (bVar2) {
        *(int *)plVar10 = iVar3;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 == 0) {
      (**(code **)(*local_9c0 + 0x10))(local_9c0);
      piVar14 = (int *)((long)local_9c0 + 0xc);
      do {
        iVar3 = *piVar14;
        cVar1 = '\x01';
        bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
        if (bVar2) {
          *piVar14 = iVar3 + -1;
          cVar1 = ExclusiveMonitorsStatus();
        }
      } while (cVar1 != '\0');
      if (iVar3 + -1 == 0) {
        (**(code **)(*local_9c0 + 0x18))(local_9c0);
      }
    }
  }
  if ((undefined8 *)(local_990 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_990 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
                    /* try { // try from 009a2ab4 to 00aa2ac7 has its CatchHandler @ 009a2bd8 */
      operator_delete((undefined8 *)(local_990 + -0x18));
    }
  }
  SetupTextEntity(local_968,pEVar13,local_964);
  AddBMPRectAroundEntity(uVar6,local_968,pEVar13,0xccb887ff,0xccb887ff,1,local_964);
  SetTextShadowColor(pEVar13,0x96);
  AddHotKeyToButton(pEVar13,500000);
  SlideScreen(pEVar5,true,500,0);
  lVar7 = ___stack_chk_guard;
  if ((undefined8 *)(local_838 + -0x18) != &DAT_016128d0) {
    piVar14 = (int *)(local_838 + -8);
    do {
      iVar3 = *piVar14;
      cVar1 = '\x01';
      bVar2 = (bool)ExclusiveMonitorPass(piVar14,0x10);
      if (bVar2) {
        *piVar14 = iVar3 + -1;
        cVar1 = ExclusiveMonitorsStatus();
      }
    } while (cVar1 != '\0');
    if (iVar3 < 1) {
      operator_delete(local_838 + -0x18);
    }
  }
  Variant::~Variant((Variant *)local_498);
  Variant::~Variant((Variant *)local_4c8);
  Variant::~Variant((Variant *)local_4f8);
  Variant::~Variant((Variant *)local_528);
  Variant::~Variant((Variant *)local_558);
  Variant::~Variant((Variant *)local_588);
  Variant::~Variant((Variant *)local_378);
  Variant::~Variant((Variant *)local_3a8);
  Variant::~Variant((Variant *)local_3d8);
  Variant::~Variant((Variant *)local_408);
  Variant::~Variant((Variant *)local_438);
  Variant::~Variant((Variant *)local_468);
  if (lVar7 != local_88) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
