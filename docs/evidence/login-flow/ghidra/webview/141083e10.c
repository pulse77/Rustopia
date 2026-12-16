
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141083e10(ulonglong *param_1,undefined8 *param_2,undefined4 param_3,int param_4)

{
  undefined8 *puVar1;
  longlong *plVar2;
  int iVar3;
  ulonglong uVar4;
  bool bVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong lVar8;
  undefined8 uVar9;
  int *piVar10;
  undefined8 *puVar11;
  longlong lVar12;
  undefined1 auStack_c8 [32];
  longlong lStack_a8;
  ulonglong auStack_98 [2];
  undefined8 *puStack_88;
  undefined8 uStack_80;
  undefined8 *puStack_78;
  longlong *plStack_70;
  undefined8 uStack_68;
  ulonglong uStack_60;
  ulonglong uStack_48;
  
  uVar4 = *param_1;
  uStack_48 = DAT_142221bc0 ^ (ulonglong)auStack_c8;
  lVar12 = 0;
  auStack_98[0] = auStack_98[0] & 0xffffffff00000000;
  puVar11 = (undefined8 *)(*(longlong *)(uVar4 + 0x3a0) + 0x548);
  if (puVar11 != param_2) {
    puVar1 = param_2 + 2;
    if (0xf < (ulonglong)param_2[3]) {
      param_2 = (undefined8 *)*param_2;
    }
    FUN_14063c390(puVar11,param_2,*puVar1);
  }
  *(undefined4 *)(uVar4 + 0x458) = param_3;
  FUN_14107e0c0(uVar4,param_4);
  puVar11 = (undefined8 *)FUN_140deb890(*(undefined8 *)(uVar4 + 0x3a0),&puStack_78);
  FUN_140dbc610(*puVar11,param_4);
  plVar6 = plStack_70;
  if (plStack_70 != (longlong *)0x0) {
    LOCK();
    plVar2 = plStack_70 + 1;
    lVar8 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_70)(plStack_70);
      LOCK();
      piVar10 = (int *)((longlong)plVar6 + 0xc);
      iVar3 = *piVar10;
      *piVar10 = *piVar10 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  *(undefined4 *)(uVar4 + 0x3b0) = 0;
  lVar8 = _DAT_142215150;
  lVar7 = DAT_14242a870;
  if ((DAT_14242a870 == 0) &&
     (auStack_98[0] = FUN_14175de24(0x18), lVar8 = lVar12, lVar7 = lVar12, auStack_98[0] != 0)) {
    lVar8 = FUN_140d92ee0(auStack_98[0]);
    lVar7 = lVar8;
  }
  DAT_14242a870 = lVar7;
  _DAT_142215150 = lVar8;
  FUN_140d937c0(DAT_14242a870);
  if (param_4 == 3) {
    uVar9 = FUN_140978910();
    puStack_78 = (undefined8 *)0x0;
    plStack_70 = (longlong *)0x0;
    uStack_68 = 0;
    uStack_60 = 0;
    puStack_78 = (undefined8 *)FUN_140607280(0x30);
    uStack_68 = 0x23;
    uStack_60 = 0x2f;
    *puStack_78 = 0x726556746c756441;
    puStack_78[1] = 0x6f69746163696669;
    puStack_78[2] = 0x796361766972506e;
    puStack_78[3] = 0x6853656369746f4e;
    *(undefined2 *)(puStack_78 + 4) = 0x776f;
    *(undefined1 *)((longlong)puStack_78 + 0x22) = 0x6e;
    *(undefined1 *)((longlong)puStack_78 + 0x23) = 0;
    lVar12 = 1;
    auStack_98[0] = CONCAT44(auStack_98[0]._4_4_,1);
    piVar10 = (int *)FUN_14097a2d0(uVar9,&puStack_78);
    if (*piVar10 == 0) {
      FUN_141277020(piVar10,0);
    }
    if (piVar10[4] == 0) {
      bVar5 = true;
      goto LAB_14107ac8d;
    }
  }
  bVar5 = false;
LAB_14107ac8d:
  if ((lVar12 != 0) && (0xf < uStack_60)) {
    if ((0xfff < uStack_60 + 1) &&
       (0x1f < (ulonglong)((longlong)puStack_78 + (-8 - puStack_78[-1])))) {
      lStack_a8 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  if (bVar5) {
    FUN_140d3caa0();
    FUN_1411de080(*(undefined8 *)(uVar4 + 0x4a8),0,0);
    plStack_70 = (longlong *)0x0;
    uStack_68 = 5;
    uStack_60 = 0xf;
    puStack_78 = (undefined8 *)0x6168706c61;
    uVar9 = FUN_141247740(*(longlong *)(uVar4 + 0x4b0) + 0x118,&puStack_78);
    FUN_141277060(uVar9);
    if (0xf < uStack_60) {
      if ((0xfff < uStack_60 + 1) &&
         (0x1f < (ulonglong)((longlong)puStack_78 + (-8 - puStack_78[-1])))) {
        lStack_a8 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_141770bb8(0,0,0,0);
      }
      thunk_FUN_1417db760();
    }
    auStack_98[0] = uVar4;
    FUN_141072d00(&puStack_88,auStack_98);
    puStack_78 = puStack_88;
    plStack_70 = (longlong *)uStack_80;
    puStack_88 = (undefined8 *)0x0;
    uStack_80 = 0;
    FUN_14107b820(uVar4,&puStack_78);
  }
  else {
    lStack_a8 = *(longlong *)(uVar4 + 0x3a0) + 0x548;
    FUN_14107df40(uVar4,uVar4 + 0x3f0,*(undefined4 *)(uVar4 + 0x410),*(undefined4 *)(uVar4 + 0x414))
    ;
  }
  return;
}

