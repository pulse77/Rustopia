
/* WARNING: Removing unreachable block (ram,0x009a0cc4) */
/* WARNING: Removing unreachable block (ram,0x009a0c84) */
/* WARNING: Removing unreachable block (ram,0x009a0d8c) */
/* WARNING: Removing unreachable block (ram,0x009a0d4c) */
/* WARNING: Removing unreachable block (ram,0x009a0c44) */
/* WARNING: Removing unreachable block (ram,0x009a0c04) */
/* WARNING: Removing unreachable block (ram,0x009a0bc4) */
/* WARNING: Removing unreachable block (ram,0x009a0b84) */
/* WARNING: Removing unreachable block (ram,0x009a0b44) */
/* WARNING: Removing unreachable block (ram,0x009a0b04) */
/* WARNING: Removing unreachable block (ram,0x009a0ac4) */
/* WARNING: Removing unreachable block (ram,0x009a0a84) */
/* WARNING: Removing unreachable block (ram,0x009a0a44) */
/* WARNING: Removing unreachable block (ram,0x009a0a04) */
/* WARNING: Removing unreachable block (ram,0x009a09c4) */
/* WARNING: Removing unreachable block (ram,0x009a0984) */
/* WARNING: Removing unreachable block (ram,0x009a0964) */
/* WARNING: Removing unreachable block (ram,0x009a09a4) */
/* WARNING: Removing unreachable block (ram,0x009a09e4) */
/* WARNING: Removing unreachable block (ram,0x009a0a24) */
/* WARNING: Removing unreachable block (ram,0x009a0a64) */
/* WARNING: Removing unreachable block (ram,0x009a0aa4) */
/* WARNING: Removing unreachable block (ram,0x009a0ae4) */
/* WARNING: Removing unreachable block (ram,0x009a0b24) */
/* WARNING: Removing unreachable block (ram,0x009a0b64) */
/* WARNING: Removing unreachable block (ram,0x009a0ba4) */
/* WARNING: Removing unreachable block (ram,0x009a0be4) */
/* WARNING: Removing unreachable block (ram,0x009a0c24) */
/* WARNING: Removing unreachable block (ram,0x009a0c64) */
/* WARNING: Removing unreachable block (ram,0x009a0d6c) */
/* WARNING: Removing unreachable block (ram,0x009a0dac) */
/* WARNING: Removing unreachable block (ram,0x009a0ca4) */
/* WARNING: Removing unreachable block (ram,0x009a0ce4) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* ServerInfoHTTPFinish(VariantList*) */

void ServerInfoHTTPFinish(VariantList *param_1)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  uint uVar5;
  int iVar6;
  int iVar7;
  App *pAVar8;
  long lVar9;
  long *plVar10;
  ENetClient *pEVar11;
  int *piVar12;
  ulong uVar13;
  undefined1 auStack_228 [8];
  long local_220;
  long local_218;
  long local_210;
  long local_208;
  long local_200;
  undefined1 auStack_1f8 [8];
  long local_1f0;
  undefined1 auStack_1e8 [8];
  long local_1e0;
  long local_1d8;
  undefined1 auStack_1d0 [8];
  long local_1c8;
  undefined1 auStack_1c0 [8];
  long local_1b8;
  undefined1 auStack_1b0 [8];
  long local_1a8;
  char *local_1a0;
  undefined1 auStack_198 [8];
  long local_190;
  undefined1 auStack_188 [8];
  long local_180;
  long local_178;
  undefined1 auStack_170 [8];
  long local_168;
  undefined1 auStack_160 [8];
  long local_158;
  char *local_150;
  undefined1 auStack_148 [8];
  long local_140;
  undefined1 auStack_138 [8];
  long local_130;
  long local_128;
  undefined1 auStack_120 [8];
  long local_118;
  undefined1 auStack_110 [8];
  long local_108;
  char *local_100;
  undefined1 auStack_f8 [8];
  long local_f0;
  undefined1 auStack_e8 [8];
  long local_e0;
  char *local_d8;
  undefined1 auStack_d0 [8];
  long local_c8;
  undefined1 auStack_c0 [8];
  long local_b8;
  char *local_b0;
  undefined1 auStack_a8 [8];
  long local_a0;
  undefined1 auStack_98 [8];
  long local_90;
  long local_88 [2];
  TextScanner aTStack_78 [32];
  long local_58;

  lVar4 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  if (*(int *)param_1 == 0) {
    *(undefined4 *)param_1 = 6;
    *(undefined8 *)(param_1 + 8) = 0;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(param_1 + 0x28) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(param_1 + 0x28),param_1);
    }
  }
  TextScanner::TextScanner(aTStack_78,*(char **)(param_1 + 0x50));
  FUN_010edbf8(&local_90,"server",auStack_98);
  FUN_010edbf8(&local_a0,&DAT_01125369,auStack_a8);
                    /* try { // try from 0099ff24 to 00a9ff37 has its CatchHandler @ 0099ffe8 */
  TextScanner::GetParmString(local_88,aTStack_78,&local_90,1,&local_a0);
                    /* try { // try from 0099ff38 to 00a9ff5b has its CatchHandler @ 0099fdfc */
  if ((undefined8 *)(local_a0 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_a0 + -8);
    do {
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 009a0970 to 00aa097b has its CatchHandler @ 009a0cd4 */
    if (iVar6 < 1) {
                    /* try { // try from 009a097c to 00aa09af has its CatchHandler @ 009a08c0 */
      operator_delete((undefined8 *)(local_a0 + -0x18));
    }
  }
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_90 + -8);
    do {
      iVar6 = *piVar12;
                    /* try { // try from 009a0544 to 00aa060f has its CatchHandler @ 009a0544
                       catch() { ... } // from try @ 009a0544 with catch @ 009a0544
                       catch() { ... } // from try @ 009a0620 with catch @ 009a0544
                       catch() { ... } // from try @ 009a0674 with catch @ 009a0544 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
                    /* try { // try from 0099ff5c to 00a9ff5f has its CatchHandler @ 009a00fc */
                    /* try { // try from 0099ff60 to 00a9ff73 has its CatchHandler @ 0099fdfc */
  FUN_010edbf8(&local_b8,"port",auStack_c0);
                    /* try { // try from 0099ff74 to 00a9ff83 has its CatchHandler @ 009a0110 */
  FUN_010edbf8(&local_c8,&DAT_01125369,auStack_d0);
                    /* try { // try from 0099ff84 to 00aa01fb has its CatchHandler @ 0099fdfc */
  TextScanner::GetParmString(&local_b0,aTStack_78,&local_b8,1,&local_c8);
  uVar5 = atoi(local_b0);
  uVar13 = (ulong)uVar5;
  if (local_b0 + -0x18 != (char *)&DAT_016128d0) {
    piVar12 = (int *)(local_b0 + -8);
    do {
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* try { // try from 009a09b0 to 00aa09c7 has its CatchHandler @ 009a0c30 */
    if (iVar6 < 1) {
      operator_delete(local_b0 + -0x18);
    }
  }
  if ((undefined8 *)(local_c8 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_c8 + -8);
    do {
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_c8 + -0x18));
    }
  }
  if ((undefined8 *)(local_b8 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_b8 + -8);
    do {
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_b8 + -0x18));
    }
  }
  FUN_010edbf8(&local_e0,"maint",auStack_e8);
                    /* catch() { ... } // from try @ 0099ff24 with catch @ 0099ffe8 */
  FUN_010edbf8(&local_f0,&DAT_01125369,auStack_f8);
  TextScanner::GetParmString(&local_d8,aTStack_78,&local_e0,1,&local_f0);
  if ((undefined8 *)(local_f0 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_f0 + -8);
    do {
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_f0 + -0x18));
    }
  }
  if ((undefined8 *)(local_e0 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_e0 + -8);
    do {
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_e0 + -0x18));
    }
  }
  FUN_010edbf8(&local_108,"type",auStack_110);
  FUN_010edbf8(&local_118,&DAT_01125369,auStack_120);
  TextScanner::GetParmString(&local_100,aTStack_78,&local_108,1,&local_118);
  iVar6 = atoi(local_100);
  if (local_100 + -0x18 != (char *)&DAT_016128d0) {
    piVar12 = (int *)(local_100 + -8);
                    /* try { // try from 009a0610 to 00aa061f has its CatchHandler @ 009a06d0 */
    do {
      iVar7 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 009a0620 to 00aa0643 has its CatchHandler @ 009a0544 */
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete(local_100 + -0x18);
    }
  }
  if ((undefined8 *)(local_118 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_118 + -8);
    do {
      iVar7 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 009a0644 to 00aa064f has its CatchHandler @ 009a07a0 */
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_118 + -0x18));
    }
  }
  if ((undefined8 *)(local_108 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_108 + -8);
    do {
      iVar7 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 009a0668 to 00aa0673 has its CatchHandler @ 009a07a8 */
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_108 + -0x18));
    }
  }
  FUN_010edbf8(&local_130,"beta_server",auStack_138);
  FUN_010edbf8(&local_140,&DAT_01125369,auStack_148);
  TextScanner::GetParmString(&local_128,aTStack_78,&local_130,1,&local_140);
  if ((undefined8 *)(local_140 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 009a0674 to 00aa084b has its CatchHandler @ 009a0544 */
    piVar12 = (int *)(local_140 + -8);
    do {
      iVar7 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_140 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 0099ff5c with catch @ 009a00fc */
  if ((undefined8 *)(local_130 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_130 + -8);
    do {
      iVar7 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_130 + -0x18));
    }
  }
                    /* catch() { ... } // from try @ 0099ff74 with catch @ 009a0110 */
  FUN_010edbf8(&local_158,"beta_port",auStack_160);
  FUN_010edbf8(&local_168,&DAT_01125369,auStack_170);
  TextScanner::GetParmString(&local_150,aTStack_78,&local_158,1,&local_168);
                    /* catch() { ... } // from try @ 0099fe44 with catch @ 009a0150 */
  uVar5 = atoi(local_150);
                    /* catch() { ... } // from try @ 0099fe68 with catch @ 009a0158 */
  if (local_150 + -0x18 != (char *)&DAT_016128d0) {
    piVar12 = (int *)(local_150 + -8);
    do {
      iVar7 = *piVar12;
                    /* catch() { ... } // from try @ 009a0610 with catch @ 009a06d0 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete(local_150 + -0x18);
    }
  }
  if ((undefined8 *)(local_168 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_168 + -8);
    do {
      iVar7 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_168 + -0x18));
    }
  }
  if ((undefined8 *)(local_158 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_158 + -8);
    do {
      iVar7 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_158 + -0x18));
    }
  }
  FUN_010edbf8(&local_180,"beta_maint",auStack_188);
  FUN_010edbf8(&local_190,&DAT_01125369,auStack_198);
  TextScanner::GetParmString(&local_178,aTStack_78,&local_180,1,&local_190);
  if ((undefined8 *)(local_190 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_190 + -8);
    do {
      iVar7 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_190 + -0x18));
    }
  }
  if ((undefined8 *)(local_180 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_180 + -8);
    do {
      iVar7 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar7 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar7 < 1) {
      operator_delete((undefined8 *)(local_180 + -0x18));
    }
  }
  FUN_010edbf8(&local_1a8,"beta_type",auStack_1b0);
  FUN_010edbf8(&local_1b8,&DAT_01125369,auStack_1c0);
  TextScanner::GetParmString(&local_1a0,aTStack_78,&local_1a8,1,&local_1b8);
  iVar7 = atoi(local_1a0);
                    /* try { // try from 009a0230 to 00aa026f has its CatchHandler @ 009a0230
                       catch() { ... } // from try @ 009a0230 with catch @ 009a0230
                       catch() { ... } // from try @ 009a02a0 with catch @ 009a0230
                       catch() { ... } // from try @ 009a0360 with catch @ 009a0230 */
  if (local_1a0 + -0x18 != (char *)&DAT_016128d0) {
    piVar12 = (int *)(local_1a0 + -8);
    do {
      iVar1 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete(local_1a0 + -0x18);
    }
  }
  if ((undefined8 *)(local_1b8 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_1b8 + -8);
    do {
                    /* catch() { ... } // from try @ 009a0644 with catch @ 009a07a0 */
      iVar1 = *piVar12;
                    /* catch() { ... } // from try @ 009a0668 with catch @ 009a07a8 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_1b8 + -0x18));
    }
  }
  if ((undefined8 *)(local_1a8 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_1a8 + -8);
    do {
      iVar1 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_1a8 + -0x18));
    }
  }
  pAVar8 = (App *)GetApp();
                    /* try { // try from 009a0270 to 00aa027b has its CatchHandler @ 009a0498 */
  FUN_010edbf8(&local_1c8,&DAT_0112162b,auStack_1d0);
  FUN_010edbf8(&local_1e0,&DAT_0112162b,auStack_1e8);
                    /* try { // try from 009a0294 to 00aa029f has its CatchHandler @ 009a04a0 */
                    /* try { // try from 009a02a0 to 00aa034f has its CatchHandler @ 009a0230 */
  FUN_010edbf8(&local_1f0,&DAT_01125369,auStack_1f8);
  TextScanner::GetParmString(&local_1d8,aTStack_78,&local_1e0,1,&local_1f0);
  App::SetVarStringEncrypted(pAVar8,&local_1c8,&local_1d8);
  if ((undefined8 *)(local_1d8 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_1d8 + -8);
    do {
      iVar1 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_1d8 + -0x18));
    }
  }
  if ((undefined8 *)(local_1f0 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_1f0 + -8);
    do {
      iVar1 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_1f0 + -0x18));
    }
  }
  if ((undefined8 *)(local_1e0 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_1e0 + -8);
    do {
      iVar1 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 009a09b0 with catch @ 009a0c30 */
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_1e0 + -0x18));
    }
  }
  if ((undefined8 *)(local_1c8 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_1c8 + -8);
    do {
      iVar1 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar1 < 1) {
      operator_delete((undefined8 *)(local_1c8 + -0x18));
    }
  }
  lVar9 = GetApp();
  FUN_010f1568(&local_200,lVar9 + 0xf98);
  plVar10 = (long *)(local_200 + -0x18);
  lVar9 = *plVar10;
  if (plVar10 != &DAT_016128d0) {
    piVar12 = (int *)(local_200 + -8);
    do {
      iVar1 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar1 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 009a08fc with catch @ 009a0c74 */
    if (iVar1 < 1) {
                    /* catch() { ... } // from try @ 009a0920 with catch @ 009a0c7c */
      operator_delete(plVar10);
    }
  }
  if (lVar9 != 0) {
    lVar9 = GetApp();
    FUN_010f1568(&local_208,lVar9 + 0xf98);
    FUN_010eec14(local_88,&local_208);
                    /* try { // try from 009a0350 to 00aa035f has its CatchHandler @ 009a03c8 */
    if ((undefined8 *)(local_208 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 009a0920 to 00aa092b has its CatchHandler @ 009a0c7c */
      piVar12 = (int *)(local_208 + -8);
      do {
                    /* try { // try from 009a092c to 00aa0953 has its CatchHandler @ 009a08c0 */
        iVar1 = *piVar12;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
        if (bVar3) {
          *piVar12 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_208 + -0x18));
      }
    }
                    /* try { // try from 009a0360 to 00aa0543 has its CatchHandler @ 009a0230 */
    lVar9 = GetApp();
    FUN_010f1568(&local_210,lVar9 + 0xf98);
    FUN_010eec14(&local_128,&local_210);
    if ((undefined8 *)(local_210 + -0x18) != &DAT_016128d0) {
      piVar12 = (int *)(local_210 + -8);
      do {
        iVar1 = *piVar12;
                    /* try { // try from 009a0954 to 00aa095f has its CatchHandler @ 009a0ccc */
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
        if (bVar3) {
          *piVar12 = iVar1 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar1 < 1) {
        operator_delete((undefined8 *)(local_210 + -0x18));
      }
    }
    lVar9 = GetApp();
    if (*(int *)(lVar9 + 4000) != 0) {
      lVar9 = GetApp();
      uVar13 = (ulong)*(uint *)(lVar9 + 4000);
    }
  }
  lVar9 = GetApp();
  if ((*(char *)(lVar9 + 0x1118) != '\0') && (lVar9 = GetApp(), *(char *)(lVar9 + 0xe90) == '\0')) {
    FUN_010f16e8(local_88,&local_128);
                    /* catch() { ... } // from try @ 009a0350 with catch @ 009a03c8 */
    FUN_010f16e8(&local_d8,&local_178);
    uVar13 = (ulong)uVar5;
    iVar6 = iVar7;
  }
  lVar9 = GetApp();
  *(undefined4 *)(*(long *)(lVar9 + 0xe88) + 0x120) = 0;
  lVar9 = GetApp();
  *(int *)(lVar9 + 0x1114) = iVar6;
  if (*(long *)(local_d8 + -0x18) == 0) {
    lVar9 = GetApp();
    if (*(char *)(lVar9 + 0x1118) == '\0') {
      LogToConsole("Located `wserver``, connecting...``",local_88[0],uVar13);
    }
    else {
      LogToConsole("Located `5beta server``, connecting...``",local_88[0],uVar13);
    }
    pEVar11 = (ENetClient *)GetClient();
    FUN_010f1568(&local_218,local_88);
    FUN_010edbf8(&local_220,"",auStack_228);
    ENetClient::Init(pEVar11,&local_218,uVar13,&local_220);
    if ((undefined8 *)(local_220 + -0x18) != &DAT_016128d0) {
      piVar12 = (int *)(local_220 + -8);
      do {
        iVar6 = *piVar12;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
        if (bVar3) {
          *piVar12 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_220 + -0x18));
      }
    }
    if ((undefined8 *)(local_218 + -0x18) != &DAT_016128d0) {
      piVar12 = (int *)(local_218 + -8);
      do {
        iVar6 = *piVar12;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
        if (bVar3) {
          *piVar12 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar6 < 1) {
        operator_delete((undefined8 *)(local_218 + -0x18));
                    /* try { // try from 009a0dc8 to 00aa0e23 has its CatchHandler @ 009a0dc8
                       catch() { ... } // from try @ 009a0dc8 with catch @ 009a0dc8
                       catch() { ... } // from try @ 009a0f70 with catch @ 009a0dc8
                       catch() { ... } // from try @ 009a123c with catch @ 009a0dc8 */
      }
    }
  }
  else {
    LogToConsole(local_d8);
  }
                    /* catch() { ... } // from try @ 009a0270 with catch @ 009a0498 */
                    /* catch() { ... } // from try @ 009a0294 with catch @ 009a04a0 */
  if ((undefined8 *)(local_178 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_178 + -8);
    do {
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_178 + -0x18));
    }
  }
  if ((undefined8 *)(local_128 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_128 + -8);
    do {
                    /* try { // try from 009a08c0 to 00aa08fb has its CatchHandler @ 009a08c0
                       catch() { ... } // from try @ 009a08c0 with catch @ 009a08c0
                       catch() { ... } // from try @ 009a092c with catch @ 009a08c0
                       catch() { ... } // from try @ 009a097c with catch @ 009a08c0
                       catch() { ... } // from try @ 009a09c8 with catch @ 009a08c0 */
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_128 + -0x18));
    }
  }
  if (local_d8 + -0x18 != (char *)&DAT_016128d0) {
    piVar12 = (int *)(local_d8 + -8);
    do {
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
                    /* catch() { ... } // from try @ 009a0970 with catch @ 009a0cd4 */
    if (iVar6 < 1) {
      operator_delete(local_d8 + -0x18);
    }
  }
  if ((undefined8 *)(local_88[0] + -0x18) != &DAT_016128d0) {
                    /* try { // try from 009a08fc to 00aa0907 has its CatchHandler @ 009a0c74 */
    piVar12 = (int *)(local_88[0] + -8);
    do {
      iVar6 = *piVar12;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
      if (bVar3) {
        *piVar12 = iVar6 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar6 < 1) {
      operator_delete((undefined8 *)(local_88[0] + -0x18));
    }
  }
  TextScanner::~TextScanner(aTStack_78);
  if (lVar4 != local_58) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
