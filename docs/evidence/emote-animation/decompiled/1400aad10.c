void FUN_1400aad10(longlong param_1,byte param_2,char param_3)
{
  if ((param_3 != '\0') ||
     ((*(char *)(param_1 + 0x1294) != '\t' && (*(char *)(param_1 + 0x130d) == '\0')))) {
    *(byte *)(param_1 + 0x1265) = param_2;
    *(float *)(param_1 + 0x1304) =
         (float)((uint)param_2 * 0xe) + (*(float *)(param_1 + 0x1230) - 7.0) +
         *(float *)(param_1 + 0x1250);
    *(float *)(param_1 + 0x1308) =
         (*(float *)(param_1 + 0x1234) - 12.0) + *(float *)(param_1 + 0x1254);
    if (*(longlong *)(param_1 + 0x15d0) != 0) {
      *(byte *)(*(longlong *)(param_1 + 0x15d0) + 0x131) = param_2;
    }
  }
  return;
}
