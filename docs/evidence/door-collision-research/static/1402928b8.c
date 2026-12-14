ulonglong FUN_1402928b8(longlong param_1,undefined4 param_2,longlong param_3)

{
  longlong lVar1;
  int iVar2;
  ulonglong uVar3;
  
  lVar1 = *(longlong *)(param_1 + 0x28);
  if ((((lVar1 == 0) || (*(char *)(lVar1 + 8) != '\x03')) && (*(short *)(param_1 + 0x5c) == 0)) &&
     (*(longlong *)(param_3 + 0x138) == 0)) {
    uVar3 = CONCAT71((int7)((ulonglong)lVar1 >> 8),1);
    DAT_14050bde4 = DAT_14050bde4 + 0x47;
  }
  else {
    if ((lVar1 == 0) || (*(char *)(lVar1 + 8) != '\x03')) {
      uVar3 = (ulonglong)*(ushort *)(param_1 + 0x5c);
      if (*(ushort *)(param_1 + 0x5c) == 0) {
        if (*(longlong *)(param_3 + 0x138) == 0) {
          uVar3 = 0;
        }
        else {
          uVar3 = (ulonglong)*(ushort *)(*(longlong *)(param_3 + 0x138) + 0xc);
        }
      }
      param_1 = uVar3 * 0x80 + *(longlong *)(param_3 + 0x28);
      DAT_14050bde4 = DAT_14050bde4 + 0x47;
    }
    else {
      DAT_14050bde4 = DAT_14050bde4 + 0x94;
      iVar2 = FUN_1402d3d58();
      uVar3 = (longlong)iVar2 * 0x51eb851f & 0xffffffff;
      if (iVar2 % 100 == 0x52) {
        uVar3 = (ulonglong)(uint)(int)DAT_14050bde0;
        DAT_14050bde8 = DAT_14050bde8 + (float)(int)DAT_14050bde0;
      }
    }
    if (param_1 == 0) {
      uVar3 = uVar3 & 0xffffffffffffff00;
    }
    else {
      uVar3 = FUN_1402972f0(*(undefined8 *)(param_1 + 0x28),param_2,param_1);
    }
  }
  return uVar3;
}
