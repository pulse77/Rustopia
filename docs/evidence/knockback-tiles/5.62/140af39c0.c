void FUN_140af39c0(longlong param_1,longlong param_2,float *param_3,float *param_4)

{
  longlong lVar1;
  ushort uVar2;
  undefined4 uVar3;
  float fVar4;
  float fStackX_8;
  float fStackX_c;
  float fStackX_10;
  float fStackX_14;
  
  FUN_140c6e4f0(param_2,&fStackX_8);
  fStackX_8 = fStackX_8 + 16.0;
  fStackX_c = fStackX_c + 16.0;
  fStackX_10 = *(float *)(param_1 + 0x10) * 0.5 + *(float *)(param_1 + 8);
  fStackX_14 = *(float *)(param_1 + 0x14) * 0.5 + *(float *)(param_1 + 0xc);
  uVar3 = FUN_1412b7df0(&fStackX_10,&fStackX_8);
  fVar4 = (float)FUN_1417c8b20();
  *param_3 = fVar4 * (DAT_14235cba0 - DAT_14235cbac * 0.5);
  fVar4 = (float)FUN_1417c9140(uVar3);
  *param_4 = fVar4 * (DAT_14235cba0 - DAT_14235cbac * 0.5);
  lVar1 = FUN_140c36220();
  uVar2 = FUN_140c6d720(param_2);
  FUN_140b03240(param_1,*(undefined4 *)((ulonglong)uVar2 * 0x838 + *(longlong *)(lVar1 + 8)),
                *(undefined1 *)(param_2 + 0x54),*(undefined1 *)(param_2 + 0x55));
  *(undefined1 *)(param_1 + 0xe0) = 0;
  if (*(char *)(param_1 + 0x2988) == '\a') {
    *(undefined1 *)(param_1 + 0x2988) = 0;
  }
  return;
}
