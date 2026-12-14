void FUN_14028f87c(longlong param_1,int param_2,int param_3,longlong param_4)

{
  *(char *)(param_1 + 10) = (char)param_2;
  *(char *)(param_1 + 0xb) = (char)param_3;
  *(float *)(param_1 + 0x1c) = (float)param_3 * 32.0;
  *(float *)(param_1 + 0x18) = (float)param_2 * 32.0;
  *(float *)(param_1 + 0x24) = (float)param_3 * 32.0 + 32.0;
  *(float *)(param_1 + 0x20) = (float)param_2 * 32.0 + 32.0;
  *(ushort *)(param_1 + 0xc) =
       *(short *)(param_4 + 8) * ((ushort)param_3 & 0xff) + ((ushort)param_2 & 0xff);
  return;
}
