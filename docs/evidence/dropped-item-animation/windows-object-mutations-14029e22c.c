longlong FUN_14029e22c(longlong param_1,undefined2 param_2,undefined4 *param_3,undefined1 param_4,
                      undefined1 param_5)

{
  longlong *plVar1;
  longlong lVar2;
  undefined4 uVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined **local_40;
  undefined4 local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined8 local_2c;
  undefined4 local_24;

  local_40 = WorldObject::vftable;
  local_30 = 0;
  local_38 = 0;
  local_34 = 0;
  local_2c = 0;
  local_24 = 0;
  plVar1 = (longlong *)(param_1 + 0x10);
  lVar2 = *plVar1;
  lVar4 = FUN_14029eb18(plVar1,lVar2,*(undefined8 *)(lVar2 + 8),&local_40,0xfffffffffffffffe);
  if (*(longlong *)(param_1 + 0x18) == 0x555555555555554) {
                    /* WARNING: Subroutine does not return */
    FUN_1402c6d54("list<T> too long");
  }
  *(longlong *)(param_1 + 0x18) = *(longlong *)(param_1 + 0x18) + 1;
  *(longlong *)(lVar2 + 8) = lVar4;
  **(longlong **)(lVar4 + 8) = lVar4;
  FUN_14029e150(&local_40);
  DAT_14050be2c = DAT_14050be2c + 1;
  lVar2 = *(longlong *)(*plVar1 + 8);
  *(undefined1 *)(lVar2 + 0x22) = param_4;
  *(undefined2 *)(lVar2 + 0x20) = param_2;
  *(undefined4 *)(lVar2 + 0x18) = *param_3;
  *(undefined4 *)(lVar2 + 0x1c) = param_3[1];
  *(int *)(param_1 + 8) = *(int *)(param_1 + 8) + 1;
  *(undefined4 *)(lVar2 + 0x24) = *(undefined4 *)(param_1 + 8);
  DAT_14050be30 = DAT_14050be30 + 7.0;
  *(undefined1 *)(lVar2 + 0x23) = param_5;
  uVar5 = FUN_1400a2050();
  uVar3 = FUN_1400077e8(uVar5);
  uVar3 = FUN_140008a88(uVar3);
  *(undefined4 *)(lVar2 + 0x28) = uVar3;
  return lVar2 + 0x10;
}
