
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

void FUN_140d98390(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  longlong *plVar2;
  undefined8 uVar3;
  undefined1 auStack_c8 [32];
  undefined8 uStack_a8;
  undefined *apuStack_90 [7];
  undefined **ppuStack_58;
  longlong *plStack_50;
  longlong alStack_48 [5];
  char cStack_20;
  ulonglong uStack_18;
  
  uStack_18 = DAT_142221bc0 ^ (ulonglong)auStack_c8;
  plStack_50 = param_2;
  if (*(char *)(param_1 + 8) == '\0') {
    alStack_48[1] = 0;
    alStack_48[2] = 0;
    alStack_48[3] = 0xf;
    alStack_48[0] = 0;
    plVar1 = (longlong *)param_2[7];
    if (plVar1 == (longlong *)0x0) {
                    /* WARNING: Subroutine does not return */
      FUN_1417347cc();
    }
    (**(code **)(*plVar1 + 0x10))(plVar1,alStack_48);
    if (0xf < (ulonglong)alStack_48[3]) {
      if ((0xfff < alStack_48[3] + 1U) &&
         (0x1f < (alStack_48[0] - *(longlong *)(alStack_48[0] + -8)) - 8U)) {
        uStack_a8 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_141770bb8(0,0,0,0);
      }
      thunk_FUN_1417db760();
    }
    plVar1 = (longlong *)param_2[7];
    if (plVar1 == (longlong *)0x0) {
      return;
    }
    (**(code **)(*plVar1 + 0x20))(plVar1,plVar1 != param_2);
    goto LAB_140d98517;
  }
  plVar1 = (longlong *)(param_1 + 0x18);
  if (plVar1 != param_2) {
    plVar2 = *(longlong **)(param_1 + 0x50);
    if (plVar2 != (longlong *)0x0) {
      (**(code **)(*plVar2 + 0x20))(plVar2,plVar2 != plVar1);
      *(undefined8 *)(param_1 + 0x50) = 0;
    }
    plVar2 = (longlong *)param_2[7];
    if (plVar2 != (longlong *)0x0) {
      if (plVar2 == param_2) {
        uVar3 = (**(code **)(*plVar2 + 8))(plVar2,plVar1);
        *(undefined8 *)(param_1 + 0x50) = uVar3;
        plVar1 = (longlong *)param_2[7];
        if (plVar1 == (longlong *)0x0) goto LAB_140d984bb;
        (**(code **)(*plVar1 + 0x20))(plVar1,plVar1 != param_2);
      }
      else {
        *(longlong **)(param_1 + 0x50) = plVar2;
      }
      param_2[7] = 0;
    }
  }
LAB_140d984bb:
  apuStack_90[0] = &UNK_141d58060;
  ppuStack_58 = apuStack_90;
  FUN_140d9b470(DAT_1423ff9f0,alStack_48,apuStack_90);
  if (cStack_20 != '\0') {
    FUN_14063c130(alStack_48 + 1);
  }
  plVar1 = (longlong *)param_2[7];
  if (plVar1 == (longlong *)0x0) {
    return;
  }
  (**(code **)(*plVar1 + 0x20))(plVar1,plVar1 != param_2);
LAB_140d98517:
  param_2[7] = 0;
  return;
}

