
/* WARNING: Removing unreachable block (ram,0x00a5352c) */
/* WARNING: Removing unreachable block (ram,0x00a5350c) */
/* WARNING: Removing unreachable block (ram,0x00a53570) */
/* WARNING: Removing unreachable block (ram,0x00a53184) */
/* WARNING: Removing unreachable block (ram,0x00a531ec) */
/* WARNING: Removing unreachable block (ram,0x00a5320c) */
/* WARNING: Removing unreachable block (ram,0x00a5322c) */
/* WARNING: Removing unreachable block (ram,0x00a534ec) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* ChangeStatus(std::string, int, bool) */

void ChangeStatus(undefined8 *param_1,int param_2)

{
  int iVar1;
  char cVar2;
  bool bVar3;
  undefined8 uVar4;
  long lVar5;
  int iVar6;
  undefined4 uVar7;
  Entity *pEVar8;
  long lVar9;
  undefined4 *puVar10;
  undefined8 *puVar11;
  int *piVar12;
  undefined4 uVar13;
  undefined8 uVar14;
  undefined1 auStack_130 [8];
  long local_128;
  undefined1 auStack_120 [8];
  long local_118;
  undefined1 auStack_110 [8];
  long local_108;
  undefined1 auStack_100 [8];
  long local_f8;
  float local_f0;
  undefined4 local_ec;
  undefined1 auStack_e8 [8];
  long local_e0;
  undefined1 auStack_d8 [8];
  long local_d0;
  undefined1 auStack_c8 [8];
  long local_c0;
  undefined1 auStack_b8 [8];
  long local_b0;
  undefined1 auStack_a8 [8];
  long local_a0;
  undefined1 auStack_98 [8];
  long local_90;
  long local_88;
  undefined1 auStack_80 [8];
  long local_78 [2];
  long local_68;

  lVar5 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  pEVar8 = (Entity *)GetEntityRoot();
                    /* try { // try from 00a52efc to 00b52f33 has its CatchHandler @ 00a51b24 */
  FUN_010edbf8(local_78,"WorldSelectMenu",auStack_80);
  lVar9 = Entity::GetEntityByName(pEVar8,(string *)local_78);
  if ((undefined8 *)(local_78[0] + -0x18) != &DAT_016128d0) {
                    /* try { // try from 00a5305c to 00b530ef has its CatchHandler @ 00a559c4 */
    piVar12 = (int *)(local_78[0] + -8);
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
      operator_delete((undefined8 *)(local_78[0] + -0x18));
    }
  }
                    /* try { // try from 00a52f34 to 00b53003 has its CatchHandler @ 00a559c4 */
  if (((lVar9 == 0) || (pTextEntity == (Entity *)0x0)) || (*(long *)(pTextEntity + 0xd8) == 0))
  goto LAB_00a53454;
  FUN_010edbf8(&local_90,*param_1,auStack_98);
  ToLowerCaseString((string *)&local_90);
  iVar6 = FUN_010efa20(&local_88,"start");
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_88 + -8);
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
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  if ((undefined8 *)(local_90 + -0x18) != &DAT_016128d0) {
    piVar12 = (int *)(local_90 + -8);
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
      operator_delete((undefined8 *)(local_90 + -0x18));
    }
  }
  pEVar8 = pTextEntity;
  if (iVar6 == 0) {
                    /* try { // try from 00a53004 to 00b5305b has its CatchHandler @ 00a51b24 */
    FUN_010edbf8(&local_a0,"Enter a world name to join friends or create your own!",auStack_a8);
    SetTextEntity(pEVar8,(string *)&local_a0);
    puVar11 = (undefined8 *)(local_a0 + -0x18);
    if (puVar11 != &DAT_016128d0) {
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
LAB_00a53238:
      if (iVar6 < 1) {
        operator_delete(puVar11);
      }
    }
LAB_00a53248:
    bVar3 = true;
  }
  else {
    iVar6 = FUN_010efa20(param_1,"");
    pEVar8 = pTextEntity;
    if (iVar6 == 0) {
      FUN_010edbf8(&local_b0,"Enter a unique name to create a new world!",auStack_b8);
      SetTextEntity(pEVar8,(string *)&local_b0);
      puVar11 = (undefined8 *)(local_b0 + -0x18);
      if (puVar11 != &DAT_016128d0) {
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
        goto LAB_00a53238;
      }
      goto LAB_00a53248;
    }
    if (param_2 == -1) {
      FUN_010edbf8(&local_c0,"Invalid world name - please try again!",auStack_c8);
                    /* try { // try from 00a530f0 to 00b53127 has its CatchHandler @ 00a51b24 */
      SetTextEntity(pEVar8,(string *)&local_c0);
      puVar11 = (undefined8 *)(local_c0 + -0x18);
      if (puVar11 != &DAT_016128d0) {
        piVar12 = (int *)(local_c0 + -8);
        do {
          iVar6 = *piVar12;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
          if (bVar3) {
            *piVar12 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
                    /* try { // try from 00a53128 to 00b53137 has its CatchHandler @ 00a559c4 */
        } while (cVar2 != '\0');
        goto LAB_00a53238;
      }
      goto LAB_00a53248;
    }
    if (param_2 != 1) {
                    /* try { // try from 00a53138 to 00b5317b has its CatchHandler @ 00a51b24 */
      FUN_010edbf8(&local_e0,"Hit Enter or tap \'Enter World\' to join this world!",auStack_e8);
      SetTextEntity(pEVar8,(string *)&local_e0);
      puVar11 = (undefined8 *)(local_e0 + -0x18);
      if (puVar11 != &DAT_016128d0) {
        piVar12 = (int *)(local_e0 + -8);
        do {
          iVar6 = *piVar12;
          cVar2 = '\x01';
          bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
          if (bVar3) {
            *piVar12 = iVar6 + -1;
            cVar2 = ExclusiveMonitorsStatus();
          }
                    /* try { // try from 00a5317c to 00b5325b has its CatchHandler @ 00a559c4 */
        } while (cVar2 != '\0');
        goto LAB_00a53238;
      }
      goto LAB_00a53248;
    }
    FUN_010edbf8(&local_d0,"Hit Enter or tap \'Create World\' to make this world!",auStack_d8);
    SetTextEntity(pEVar8,(string *)&local_d0);
    if ((undefined8 *)(local_d0 + -0x18) != &DAT_016128d0) {
      piVar12 = (int *)(local_d0 + -8);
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
        operator_delete((undefined8 *)(local_d0 + -0x18));
      }
    }
    bVar3 = false;
  }
  local_f0 = 1.0;
  local_ec = 1;
                    /* try { // try from 00a5325c to 00b532a3 has its CatchHandler @ 00a51b24 */
  uVar14 = iPadMapY(20.0);
  uVar4 = pStartBtnEntityBG;
  uVar7 = GetTiming();
  KillEntity(uVar4,0,uVar7);
  GetFontAndScaleToFitThisLinesPerScreenY((eFont *)&local_ec,&local_f0,9.0);
  pEVar8 = pStartBtnEntity;
  if (bVar3) {
                    /* try { // try from 00a532a4 to 00b532db has its CatchHandler @ 00a559c4 */
    FUN_010edbf8(&local_118,"Enter World",auStack_120);
    SetTextEntity(pEVar8,(string *)&local_118);
    if ((undefined8 *)(local_118 + -0x18) != &DAT_016128d0) {
      piVar12 = (int *)(local_118 + -8);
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
        operator_delete((undefined8 *)(local_118 + -0x18));
      }
    }
                    /* try { // try from 00a532dc to 00b5332f has its CatchHandler @ 00a51b24 */
    SetupTextEntity(local_f0,pStartBtnEntity,local_ec);
    pEVar8 = pStartBtnEntity;
    FUN_010edbf8(&local_128,"pos2d",auStack_130);
    puVar10 = (undefined4 *)VariantDB::GetVar((VariantDB *)(pEVar8 + 0x70),(string *)&local_128);
    uVar7 = iPadMapX(600.0);
    uVar13 = iPadMapY(630.0);
                    /* try { // try from 00a53330 to 00b533ef has its CatchHandler @ 00a559c4 */
    *puVar10 = 3;
    puVar10[4] = uVar7;
    puVar10[5] = uVar13;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar10 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar10 + 10),(Variant *)puVar10);
    }
    puVar11 = (undefined8 *)(local_128 + -0x18);
    if (puVar11 != &DAT_016128d0) {
      piVar12 = (int *)(local_128 + -8);
      do {
        iVar6 = *piVar12;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
        if (bVar3) {
          *piVar12 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
LAB_00a534f8:
      if (iVar6 < 1) {
        operator_delete(puVar11);
      }
    }
  }
  else {
    FUN_010edbf8(&local_f8,"Create World",auStack_100);
    SetTextEntity(pEVar8,(string *)&local_f8);
    if ((undefined8 *)(local_f8 + -0x18) != &DAT_016128d0) {
      piVar12 = (int *)(local_f8 + -8);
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
        operator_delete((undefined8 *)(local_f8 + -0x18));
      }
    }
    SetupTextEntity(local_f0,pStartBtnEntity,local_ec);
    pEVar8 = pStartBtnEntity;
    FUN_010edbf8(&local_108,"pos2d",auStack_110);
    puVar10 = (undefined4 *)VariantDB::GetVar((VariantDB *)(pEVar8 + 0x70),(string *)&local_108);
    uVar7 = iPadMapX(531.0);
                    /* try { // try from 00a533f0 to 00b5347b has its CatchHandler @ 00a51b24 */
    uVar13 = iPadMapY(630.0);
    *puVar10 = 3;
    puVar10[4] = uVar7;
    puVar10[5] = uVar13;
    if (*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
          **)(puVar10 + 10) !=
        (signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
         *)0x0) {
      boost::
      signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
      ::operator()(*(signal1<void,Variant*,boost::last_value<void>,int,std::less<int>,boost::function<void(Variant*)>>
                     **)(puVar10 + 10),(Variant *)puVar10);
    }
    puVar11 = (undefined8 *)(local_108 + -0x18);
    if (puVar11 != &DAT_016128d0) {
      piVar12 = (int *)(local_108 + -8);
      do {
        iVar6 = *piVar12;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar12,0x10);
        if (bVar3) {
          *piVar12 = iVar6 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      goto LAB_00a534f8;
    }
  }
  pStartBtnEntityBG =
       AddBMPRectAroundEntity(uVar14,local_f0,pStartBtnEntity,0xccb887ff,0xccb887ff,1,local_ec);
LAB_00a53454:
  if (lVar5 == local_68) {
                    /* try { // try from 00a5347c to 00b534c3 has its CatchHandler @ 00a559c4 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
