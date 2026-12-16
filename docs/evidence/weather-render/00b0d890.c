
/* Background_Customizable::AddBackgroundObject(Background_Customizable::RenderObject) */

void __thiscall
Background_Customizable::AddBackgroundObject(Background_Customizable *this,RenderObject *param_2)

{
  if (*(RenderObject **)(this + 0x228) != *(RenderObject **)(this + 0x230)) {
    RenderObject::RenderObject(*(RenderObject **)(this + 0x228),param_2);
    *(long *)(this + 0x228) = *(long *)(this + 0x228) + 0x428;
    return;
  }
  std::
  vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
  ::_M_emplace_back_aux<Background_Customizable::RenderObject_const&>
            ((vector<Background_Customizable::RenderObject,std::allocator<Background_Customizable::RenderObject>>
              *)(this + 0x220),param_2);
  return;
}

