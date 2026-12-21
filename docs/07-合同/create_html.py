#!/usr/bin/env python
# -*- coding: utf-8 -*-
"""
将PDF文件转换为HTML文件，便于Java代码进行DOM解析
"""

import os
import sys
import re
import html
from pathlib import Path

try:
    import pdfplumber
except ImportError:
    print("错误: 未安装 pdfplumber 库")
    print("请运行: pip install pdfplumber")
    sys.exit(1)


def is_heading(text):
    """
    判断文本是否为标题
    
    Args:
        text: 待判断的文本
        
    Returns:
        bool: 是否为标题
    """
    text = text.strip()
    # 匹配"第X条"、"第X章"等格式
    pattern = r'^第[一二三四五六七八九十\d]+[条章]'
    if re.match(pattern, text):
        return True
    # 匹配"一、"、"二、"等二级标题格式
    pattern2 = r'^[一二三四五六七八九十]+[、.]'
    if re.match(pattern2, text) and len(text) < 50:  # 二级标题通常较短
        return True
    return False


def is_list_item(text):
    """
    判断文本是否为列表项
    
    Args:
        text: 待判断的文本
        
    Returns:
        bool: 是否为列表项
    """
    text = text.strip()
    # 以数字加点开头（如"1."、"2."）
    if re.match(r'^\d+\.', text):
        return True
    # 以"-"或"•"开头
    if text.startswith('-') or text.startswith('•'):
        return True
    # 以中文数字加点开头（如"一、"、"二、"）
    if re.match(r'^[一二三四五六七八九十]+[、.]', text):
        return True
    return False


def escape_html(text):
    """
    转义HTML特殊字符
    
    Args:
        text: 待转义的文本
        
    Returns:
        str: 转义后的文本
    """
    return html.escape(text)


def process_text_blocks(text):
    """
    处理文本块，识别段落、标题、列表等
    
    Args:
        text: 原始文本
        
    Returns:
        list: 处理后的文本块列表，每个元素为(type, content)元组
              type: 'heading', 'list', 'paragraph'
    """
    if not text:
        return []
    
    blocks = []
    # 先按单换行分割
    lines = [line.strip() for line in text.split('\n') if line.strip()]
    
    if not lines:
        return []
    
    current_block = []
    current_type = None
    
    for line in lines:
        # 检查是否为标题
        if is_heading(line):
            # 保存之前的块
            if current_block:
                blocks.append((current_type, ' '.join(current_block)))
                current_block = []
            # 添加标题（判断是一级还是二级标题）
            if re.match(r'^第[一二三四五六七八九十\d]+[条章]', line):
                blocks.append(('heading', line))
            else:
                # 二级标题使用h3
                blocks.append(('heading2', line))
            current_type = None
        # 检查是否为列表项
        elif is_list_item(line):
            # 保存之前的块
            if current_block and current_type != 'list':
                blocks.append((current_type, ' '.join(current_block)))
                current_block = []
            # 添加列表项
            if current_type == 'list':
                # 如果前一个也是列表项，合并或分开处理
                blocks.append(('list', line))
            else:
                current_block = [line]
                current_type = 'list'
        else:
            # 普通文本行
            if current_type == 'list' and current_block:
                # 如果之前是列表项，先保存
                blocks.append(('list', ' '.join(current_block)))
                current_block = []
            
            if not current_block:
                current_type = 'paragraph'
            current_block.append(line)
    
    # 保存最后一个块
    if current_block:
        blocks.append((current_type, ' '.join(current_block)))
    
    return blocks


def pdf_to_html(pdf_path, html_path):
    """
    将PDF文件转换为HTML文件
    
    Args:
        pdf_path: PDF文件路径
        html_path: 输出的HTML文件路径
    """
    if not os.path.exists(pdf_path):
        print(f"错误: PDF文件不存在: {pdf_path}")
        return False
    
    print(f"正在读取PDF文件: {pdf_path}")
    
    html_content = []
    html_content.append('<!DOCTYPE html>')
    html_content.append('<html lang="zh-CN">')
    html_content.append('<head>')
    html_content.append('    <meta charset="UTF-8">')
    html_content.append('    <meta name="viewport" content="width=device-width, initial-scale=1.0">')
    html_content.append('    <title>委托授权合同</title>')
    html_content.append('    <style>')
    html_content.append('        body { font-family: "Microsoft YaHei", "SimSun", sans-serif; padding: 20px; line-height: 1.8; }')
    html_content.append('        .page { margin-bottom: 30px; page-break-after: always; }')
    html_content.append('        .paragraph { margin: 10px 0; white-space: pre-wrap; }')
    html_content.append('        .heading { font-weight: bold; font-size: 1.2em; margin: 15px 0 10px 0; }')
    html_content.append('        .heading2 { font-weight: bold; font-size: 1.1em; margin: 12px 0 8px 0; }')
    html_content.append('        .section { margin: 20px 0; }')
    html_content.append('        .list-item { margin: 5px 0 5px 20px; }')
    html_content.append('    </style>')
    html_content.append('</head>')
    html_content.append('<body>')
    
    try:
        with pdfplumber.open(pdf_path) as pdf:
            total_pages = len(pdf.pages)
            print(f"PDF共有 {total_pages} 页")
            
            for page_num, page in enumerate(pdf.pages, start=1):
                print(f"正在处理第 {page_num}/{total_pages} 页...")
                
                html_content.append(f'    <div class="page" data-page="{page_num}">')
                
                # 提取文本
                text = page.extract_text()
                
                if text:
                    # 处理文本块
                    blocks = process_text_blocks(text)
                    
                    for block_type, block_content in blocks:
                        escaped_content = escape_html(block_content)
                        
                        if block_type == 'heading':
                            html_content.append(f'        <h2 class="heading">{escaped_content}</h2>')
                        elif block_type == 'heading2':
                            html_content.append(f'        <h3 class="heading2">{escaped_content}</h3>')
                        elif block_type == 'list':
                            html_content.append(f'        <div class="list-item">{escaped_content}</div>')
                        else:
                            html_content.append(f'        <div class="paragraph">{escaped_content}</div>')
                
                # 提取表格（如果有）
                tables = page.extract_tables()
                if tables:
                    for table in tables:
                        html_content.append('        <table border="1" style="border-collapse: collapse; width: 100%; margin: 10px 0;">')
                        for row in table:
                            html_content.append('            <tr>')
                            for cell in row:
                                cell_text = escape_html(str(cell)) if cell else ''
                                html_content.append(f'                <td style="padding: 5px; border: 1px solid #000;">{cell_text}</td>')
                            html_content.append('            </tr>')
                        html_content.append('        </table>')
                
                html_content.append('    </div>')
        
        html_content.append('</body>')
        html_content.append('</html>')
        
        # 写入HTML文件
        html_text = '\n'.join(html_content)
        
        # 确保输出目录存在
        os.makedirs(os.path.dirname(html_path), exist_ok=True)
        
        with open(html_path, 'w', encoding='utf-8') as f:
            f.write(html_text)
        
        print(f"成功生成HTML文件: {html_path}")
        return True
        
    except Exception as e:
        print(f"错误: 处理PDF时发生异常: {str(e)}")
        import traceback
        traceback.print_exc()
        return False


def main():
    """主函数"""
    # 获取脚本所在目录
    script_dir = Path(__file__).parent.absolute()
    
    # PDF文件路径
    pdf_path = script_dir / "委托授权合同.pdf"
    
    # HTML输出路径
    html_path = script_dir / "委托授权合同.html"
    
    print("=" * 50)
    print("PDF转HTML转换工具")
    print("=" * 50)
    
    success = pdf_to_html(str(pdf_path), str(html_path))
    
    if success:
        print("\n转换完成！")
        print(f"输出文件: {html_path}")
    else:
        print("\n转换失败！")
        sys.exit(1)


if __name__ == "__main__":
    main()

