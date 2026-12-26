/* ApplyPadding(CL_Rectf*, CL_Rectf const&) */
void ApplyPadding(CL_Rectf *param_1,CL_Rectf *param_2)
{
  *(float *)param_1 = *(float *)param_1 - *(float *)param_2;
  *(float *)(param_1 + 8) = *(float *)(param_2 + 8) + *(float *)(param_1 + 8);
  *(float *)(param_1 + 4) = *(float *)(param_1 + 4) - *(float *)(param_2 + 4);
  *(float *)(param_1 + 0xc) = *(float *)(param_2 + 0xc) + *(float *)(param_1 + 0xc);
  return;
}