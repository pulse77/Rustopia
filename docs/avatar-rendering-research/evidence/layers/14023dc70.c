
void FUN_14023dc70(longlong param_1)

{
  byte bVar1;
  short sVar2;
  longlong lVar3;
  undefined8 uVar4;
  undefined4 local_18;
  undefined4 local_14;
  
  lVar3 = FUN_1400a6e70();
  if (((*(longlong *)(lVar3 + 0x128) != 0) &&
      (lVar3 = FUN_1400a6e70(), *(longlong *)(*(longlong *)(lVar3 + 0x128) + 0x138) != 0)) &&
     (lVar3 = FUN_1400a6e70(),
     *(longlong *)(*(longlong *)(*(longlong *)(lVar3 + 0x128) + 0x138) + 0x28) != 0)) {
    lVar3 = FUN_1400a6e70();
    sVar2 = FUN_140292ca0(*(undefined8 *)(*(longlong *)(lVar3 + 0x128) + 0x138));
    if (((sVar2 == 0x12c2) &&
        (lVar3 = FUN_1400a6e70(),
        0x7f < *(byte *)(*(longlong *)(*(longlong *)(*(longlong *)(lVar3 + 0x128) + 0x138) + 0x28) +
                        9))) &&
       (lVar3 = FUN_1400a6e70(),
       *(int *)(*(longlong *)(*(longlong *)(*(longlong *)(lVar3 + 0x128) + 0x138) + 0x28) + 0xc) ==
       *(int *)(param_1 + 0x1e4))) {
      return;
    }
  }
  local_18 = 0x3f800000;
  local_14 = 0x3f800000;
  bVar1 = FUN_14025ca5c(param_1 + 0x398);
  uVar4 = FUN_1400f0780();
  FUN_1400da838(uVar4,param_1 + 0x3c8,0xc0800000,0x40800000,
                (int)(longlong)(((float)bVar1 / 255.0) * 128.0),&local_18,0);
  return;
}


