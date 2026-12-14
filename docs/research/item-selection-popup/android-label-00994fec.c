/* WARNING: Removing unreachable block (ram,0x00995318) */
/* WARNING: Removing unreachable block (ram,0x009953b8) */
/* WARNING: Removing unreachable block (ram,0x00995378) */
/* WARNING: Removing unreachable block (ram,0x00995358) */
/* WARNING: Removing unreachable block (ram,0x00995398) */
/* WARNING: Removing unreachable block (ram,0x009952f8) */
/* WARNING: Removing unreachable block (ram,0x00995338) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* BlitLabelOfInventoryItem(CL_Vec2<float>, ItemInfo*) */

void BlitLabelOfInventoryItem(undefined4 *param_1,long param_2)

{
  ulong uVar1;
  char cVar2;
  bool bVar3;
  long lVar4;
  long *plVar5;
  undefined8 *puVar6;
  int *piVar7;
  int iVar8;
  long local_88;
  undefined4 local_80;
  undefined4 local_7c;
  long local_78;
  long local_70;
  long local_68;
  long local_60;
  long local_58;
  long local_50;
  undefined1 *local_48 [2];
  long local_38;

  lVar4 = ___stack_chk_guard;
  local_38 = ___stack_chk_guard;
  local_48[0] = &DAT_016128e8;
  if (*(ushort *)(param_2 + 0xb0) < 999) {
                    /* catch() { ... } // from try @ 00994f6c with catch @ 00995040 */
    ItemInfo::GetBaseName(SUB81(param_2,0));
    plVar5 = (long *)FUN_010ee814(&local_68," (Rarity: `$",0xc);
    local_60 = *plVar5;
    *plVar5 = (long)&DAT_016128e8;
    toString<unsigned_short>(*(ushort *)(param_2 + 0xb0));
    uVar1 = *(long *)(local_70 + -0x18) + *(long *)(local_60 + -0x18);
                    /* catch() { ... } // from try @ 00994f54 with catch @ 00995094 */
    if ((*(ulong *)(local_60 + -0x10) < uVar1) && (uVar1 <= *(ulong *)(local_70 + -0x10))) {
      plVar5 = (long *)FUN_010f03d0(&local_70,0);
    }
    else {
      plVar5 = (long *)FUN_010ee654(&local_60,&local_70);
    }
    local_58 = *plVar5;
    *plVar5 = (long)&DAT_016128e8;
                    /* try { // try from 00995128 to 00a95213 has its CatchHandler @ 009950b0 */
    plVar5 = (long *)FUN_010ee814(&local_58,"``)",3);
    local_50 = *plVar5;
    *plVar5 = (long)&DAT_016128e8;
    FUN_010eec14(local_48,&local_50);
    if ((undefined8 *)(local_50 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_50 + -8);
      do {
        iVar8 = *piVar7;
                    /* try { // try from 00995258 to 00a9528b has its CatchHandler @ 00995308 */
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar8 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar8 < 1) {
        operator_delete((undefined8 *)(local_50 + -0x18));
      }
    }
    if ((undefined8 *)(local_58 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_58 + -8);
      do {
        iVar8 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar8 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar8 < 1) {
        operator_delete((undefined8 *)(local_58 + -0x18));
      }
    }
    if ((undefined8 *)(local_70 + -0x18) != &DAT_016128d0) {
                    /* try { // try from 0099528c to 00a95377 has its CatchHandler @ 00995214 */
      piVar7 = (int *)(local_70 + -8);
      do {
        iVar8 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar8 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
                    /* try { // try from 009953a8 to 00a953bb has its CatchHandler @ 00995520 */
      if (iVar8 < 1) {
        operator_delete((undefined8 *)(local_70 + -0x18));
      }
    }
    if ((undefined8 *)(local_60 + -0x18) != &DAT_016128d0) {
      piVar7 = (int *)(local_60 + -8);
      do {
        iVar8 = *piVar7;
        cVar2 = '\x01';
        bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
        if (bVar3) {
          *piVar7 = iVar8 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
      if (iVar8 < 1) {
        operator_delete((undefined8 *)(local_60 + -0x18));
      }
    }
    puVar6 = (undefined8 *)(local_68 + -0x18);
    if (puVar6 == &DAT_016128d0) goto LAB_00995194;
    piVar7 = (int *)(local_68 + -8);
    do {
      iVar8 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar8 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
  }
  else {
                    /* catch() { ... } // from try @ 00995128 with catch @ 009950b0 */
    ItemInfo::GetBaseName(SUB81(param_2,0));
    FUN_010eec14(local_48,&local_78);
    puVar6 = (undefined8 *)(local_78 + -0x18);
    if (puVar6 == &DAT_016128d0) goto LAB_00995194;
                    /* try { // try from 009950dc to 00a950ef has its CatchHandler @ 009951f8 */
    piVar7 = (int *)(local_78 + -8);
    do {
      iVar8 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar8 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
                    /* try { // try from 009950f4 to 00a95127 has its CatchHandler @ 009951a4 */
    } while (cVar2 != '\0');
  }
                    /* catch() { ... } // from try @ 00995258 with catch @ 00995308 */
  if (iVar8 < 1) {
    operator_delete(puVar6);
  }
LAB_00995194:
  local_80 = *param_1;
  local_7c = param_1[1];
                    /* catch() { ... } // from try @ 009950f4 with catch @ 009951a4 */
  FUN_010f1568(&local_88,local_48);
  BlitLabel(&local_80,&local_88);
  if ((undefined8 *)(local_88 + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_88 + -8);
    do {
      iVar8 = *piVar7;
                    /* catch() { ... } // from try @ 0099528c with catch @ 00995214 */
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar8 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar8 < 1) {
      operator_delete((undefined8 *)(local_88 + -0x18));
    }
  }
  if ((undefined8 *)(local_48[0] + -0x18) != &DAT_016128d0) {
    piVar7 = (int *)(local_48[0] + -8);
    do {
      iVar8 = *piVar7;
      cVar2 = '\x01';
      bVar3 = (bool)ExclusiveMonitorPass(piVar7,0x10);
      if (bVar3) {
        *piVar7 = iVar8 + -1;
        cVar2 = ExclusiveMonitorsStatus();
      }
    } while (cVar2 != '\0');
    if (iVar8 < 1) {
      operator_delete(local_48[0] + -0x18);
    }
  }
  if (lVar4 == local_38) {
                    /* catch() { ... } // from try @ 009950dc with catch @ 009951f8 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
